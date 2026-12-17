//! Safe file storage: name sanitising, race-safe unique paths, streaming writes.

use bytes::Bytes;
use futures_util::Stream;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SavedFile {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    /// Unix time in milliseconds.
    pub at: u64,
}

/// `<base>/From iPhone`; `base` is the user's Documents folder.
pub fn target_dir(base: &Path) -> PathBuf {
    base.join("From iPhone")
}

/// Moves the files of an old "From iPhone" folder (e.g. on the Desktop, where versions
/// before 0.1.3 saved) into `new`, keeping both copies' files if `new` already has some
/// (clashing names become "name (1).ext"). Removes `old` once it's empty.
/// Returns (old path, new path) for every file moved.
pub fn migrate_folder(old: &Path, new: &Path) -> std::io::Result<Vec<(PathBuf, PathBuf)>> {
    let mut moved = Vec::new();
    if !old.is_dir() || old == new {
        return Ok(moved);
    }
    std::fs::create_dir_all(new)?;
    for entry in std::fs::read_dir(old)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(".partial-") {
            let _ = std::fs::remove_file(entry.path());
            continue;
        }
        let dest = if new.join(&name).exists() { claim_unique_path(new, &name)? } else { new.join(&name) };
        match std::fs::rename(entry.path(), &dest) {
            Ok(()) => moved.push((entry.path(), dest)),
            Err(e) => {
                // e.g. a different drive: copy (files only), then delete the original.
                if entry.file_type()?.is_file() && std::fs::copy(entry.path(), &dest).is_ok() {
                    std::fs::remove_file(entry.path())?;
                    moved.push((entry.path(), dest));
                } else {
                    let _ = std::fs::remove_file(&dest);
                    return Err(e);
                }
            }
        }
    }
    let _ = std::fs::remove_dir(old); // only succeeds once empty
    Ok(moved)
}

const MAX_NAME_BYTES: usize = 200;
const RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// True for "photo.PNG" / "report.docx"; false for "IMG_0328", "Mr. Smith", "Version 1.0 notes".
pub fn has_extension(name: &str) -> bool {
    let (_, ext) = split_ext(name);
    let ext = ext.trim_start_matches('.');
    (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric())
        && ext.chars().any(|c| c.is_ascii_alphabetic())
}

/// Guesses an extension from a file's first bytes. iOS Shortcuts' "Name" leaves the
/// extension off, and without one Windows can't open the file.
pub fn sniff_extension(head: &[u8]) -> Option<&'static str> {
    let ftyp = |brands: &[&[u8]]| head.len() >= 12 && &head[4..8] == b"ftyp" && brands.contains(&&head[8..12]);
    if head.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some(".PNG")
    } else if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(".JPG")
    } else if head.starts_with(b"GIF8") {
        Some(".GIF")
    } else if head.len() >= 12 && head.starts_with(b"RIFF") && &head[8..12] == b"WEBP" {
        Some(".webp")
    } else if ftyp(&[b"heic", b"heix", b"heim", b"heis", b"mif1", b"msf1"]) {
        Some(".HEIC")
    } else if ftyp(&[b"qt  "]) {
        Some(".MOV")
    } else if head.len() >= 8 && &head[4..8] == b"ftyp" {
        Some(".MP4")
    } else if head.starts_with(b"%PDF") {
        Some(".pdf")
    } else if head.starts_with(b"PK\x03\x04") {
        // Office and EPUB files are ZIPs; their first entries name what's inside.
        let has = |needle: &[u8]| head.windows(needle.len()).any(|w| w == needle);
        Some(if has(b"word/") {
            ".docx"
        } else if has(b"xl/") {
            ".xlsx"
        } else if has(b"ppt/") {
            ".pptx"
        } else if has(b"application/epub+zip") {
            ".epub"
        } else {
            ".zip"
        })
    } else if !head.is_empty() && !head.contains(&0) && is_utf8_prefix(head) {
        Some(".txt")
    } else {
        None
    }
}

/// Valid UTF-8, allowing a character cut off at the end of the sample.
fn is_utf8_prefix(b: &[u8]) -> bool {
    match std::str::from_utf8(b) {
        Ok(_) => true,
        Err(e) => e.error_len().is_none(),
    }
}

/// Enough to reach the "word/…" entry in an Office file's ZIP headers.
const SNIFF_BYTES: usize = 8192;

/// Splits "name.ext" into ("name", ".ext"); a leading dot or no dot means no extension.
fn split_ext(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    }
}

/// Makes a client-supplied name safe to create on Windows and macOS.
/// Percent-decoding is the caller's job.
pub fn sanitize_filename(raw: &str, fallback: &str) -> String {
    let last = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = last
        .chars()
        .map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c })
        .collect();
    let mut name = cleaned.trim_end_matches(['.', ' ']).trim_start().to_string();
    if name.is_empty() {
        return fallback.to_string();
    }

    let stem_lower = name.split('.').next().unwrap_or("").to_ascii_lowercase();
    if RESERVED.contains(&stem_lower.as_str()) {
        name.insert(0, '_');
    }

    if name.len() > MAX_NAME_BYTES {
        let (stem, ext) = split_ext(&name);
        let budget = MAX_NAME_BYTES.saturating_sub(ext.len());
        let mut cut = budget.min(stem.len());
        while !stem.is_char_boundary(cut) {
            cut -= 1;
        }
        name = format!("{}{}", &stem[..cut], ext);
    }
    name
}

/// Reserves a free path for `name` in `dir` by creating an empty placeholder
/// (`create_new`), so concurrent callers never get the same path.
/// Taken names become "name (1).ext", "name (2).ext", ...
pub fn claim_unique_path(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    let (stem, ext) = split_ext(name);
    for n in 0u32.. {
        let candidate = if n == 0 {
            dir.join(name)
        } else {
            dir.join(format!("{stem} ({n}){ext}"))
        };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(_) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Streams `body` to a hidden partial file in `dir`, then moves it to a unique final name.
/// On any error the partial file is removed and nothing appears in `dir`.
pub async fn save_stream<S, E>(dir: &Path, raw_name: &str, mut body: S) -> std::io::Result<SavedFile>
where
    S: Stream<Item = Result<Bytes, E>> + Unpin,
    E: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;

    tokio::fs::create_dir_all(dir).await?;
    let partial = dir.join(format!(".partial-{}", uuid::Uuid::new_v4()));

    let mut head: Vec<u8> = Vec::with_capacity(SNIFF_BYTES);
    let result: std::io::Result<u64> = async {
        let mut file = tokio::fs::File::create(&partial).await?;
        let mut size = 0u64;
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(std::io::Error::other)?;
            if head.len() < SNIFF_BYTES {
                let take = (SNIFF_BYTES - head.len()).min(chunk.len());
                head.extend_from_slice(&chunk[..take]);
            }
            file.write_all(&chunk).await?;
            size += chunk.len() as u64;
        }
        file.flush().await?;
        file.sync_all().await?;
        Ok(size)
    }
    .await;

    let size = match result {
        Ok(size) => size,
        Err(e) => {
            let _ = tokio::fs::remove_file(&partial).await;
            return Err(e);
        }
    };

    let fallback = format!("file-{}", now_ms());
    let mut name = sanitize_filename(raw_name, &fallback);
    if !has_extension(&name) {
        if let Some(ext) = sniff_extension(&head) {
            name = sanitize_filename(&format!("{name}{ext}"), &fallback);
        }
    }
    let finalize = || -> std::io::Result<PathBuf> {
        let path = claim_unique_path(dir, &name)?;
        if let Err(e) = std::fs::rename(&partial, &path) {
            let _ = std::fs::remove_file(&path);
            return Err(e);
        }
        Ok(path)
    };
    let path = match finalize() {
        Ok(p) => p,
        Err(e) => {
            let _ = std::fs::remove_file(&partial);
            return Err(e);
        }
    };

    Ok(SavedFile {
        name: path.file_name().unwrap().to_string_lossy().into_owned(),
        path,
        size,
        at: now_ms(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::stream;

    #[test]
    fn sniffs_extension_from_content() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0];
        assert_eq!(sniff_extension(&png), Some(".PNG"));
        assert_eq!(sniff_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some(".JPG"));
        assert_eq!(sniff_extension(b"\0\0\0\x18ftypheic\0\0"), Some(".HEIC"));
        assert_eq!(sniff_extension(b"\0\0\0\x14ftypqt  \0\0"), Some(".MOV"));
        assert_eq!(sniff_extension(b"\0\0\0\x18ftypmp42\0\0"), Some(".MP4"));
        assert_eq!(sniff_extension(b"%PDF-1.7"), Some(".pdf"));
        assert_eq!(sniff_extension(b"GIF89a"), Some(".GIF"));
        assert_eq!(sniff_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some(".webp"));
        assert_eq!(sniff_extension("Caf\u{e9} note".as_bytes()), Some(".txt"));
        assert_eq!(sniff_extension(&[0x00, 0x01, 0xFE]), None);
        assert_eq!(sniff_extension(b"PK\x03\x04..[Content_Types].xml..xl/workbook.xml"), Some(".xlsx"));
        assert_eq!(sniff_extension(b"PK\x03\x04..[Content_Types].xml..ppt/presentation.xml"), Some(".pptx"));
        assert_eq!(sniff_extension(b"PK\x03\x04..mimetypeapplication/epub+zip"), Some(".epub"));
        assert_eq!(sniff_extension(b"PK\x03\x04..Index/Document.iwa..Metadata/"), Some(".zip"));
    }

    #[test]
    fn migrate_moves_files_and_removes_old_folder() {
        let d = tempfile::tempdir().unwrap();
        let old = d.path().join("Desktop").join("From iPhone");
        let new = d.path().join("Documents").join("From iPhone");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("IMG_1.PNG"), b"1").unwrap();
        std::fs::write(old.join(".partial-abc"), b"junk").unwrap();
        let moved = migrate_folder(&old, &new).unwrap();
        assert_eq!(moved, vec![(old.join("IMG_1.PNG"), new.join("IMG_1.PNG"))]);
        assert!(!old.exists());
        assert_eq!(std::fs::read(new.join("IMG_1.PNG")).unwrap(), b"1");
    }

    #[test]
    fn migrate_merges_into_existing_folder_without_overwriting() {
        let d = tempfile::tempdir().unwrap();
        let (old, new) = (d.path().join("old"), d.path().join("new"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("a.txt"), b"old").unwrap();
        std::fs::write(new.join("a.txt"), b"new").unwrap();
        let moved = migrate_folder(&old, &new).unwrap();
        assert_eq!(moved[0].1, new.join("a (1).txt"));
        assert_eq!(std::fs::read(new.join("a.txt")).unwrap(), b"new");
        assert_eq!(std::fs::read(new.join("a (1).txt")).unwrap(), b"old");
    }

    #[test]
    fn migrate_without_old_folder_does_nothing() {
        let d = tempfile::tempdir().unwrap();
        assert!(migrate_folder(&d.path().join("nope"), &d.path().join("new")).unwrap().is_empty());
        assert!(!d.path().join("new").exists());
    }

    #[test]
    fn has_extension_rules() {
        assert!(has_extension("IMG_1.PNG"));
        assert!(has_extension("report.docx"));
        assert!(!has_extension("IMG_0328"));
        assert!(!has_extension("Mr. Smith"));
        assert!(!has_extension("Version 1.0 notes"));
    }

    #[tokio::test]
    async fn adds_extension_when_name_has_none() {
        let d = tempfile::tempdir().unwrap();
        let png = Bytes::from_static(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3]);
        let f = save_stream(d.path(), "IMG_0328", stream::iter([Ok::<_, std::io::Error>(png)])).await.unwrap();
        assert_eq!(f.name, "IMG_0328.PNG");
        let docx = Bytes::from_static(b"PK\x03\x04....[Content_Types].xml....word/document.xml");
        let f = save_stream(d.path(), "Report", stream::iter([Ok::<_, std::io::Error>(docx)])).await.unwrap();
        assert_eq!(f.name, "Report.docx");
        let zip = Bytes::from_static(b"PK\x03\x04");
        let f = save_stream(d.path(), "notes.docx", stream::iter([Ok::<_, std::io::Error>(zip)])).await.unwrap();
        assert_eq!(f.name, "notes.docx");
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .map(|rd| rd.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        v.sort();
        v
    }

    #[test]
    fn target_dir_is_from_iphone() {
        assert_eq!(target_dir(Path::new("/d")), Path::new("/d").join("From iPhone"));
    }

    #[test]
    fn sanitize_strips_paths() {
        assert_eq!(sanitize_filename("../../etc/passwd", "f"), "passwd");
        assert_eq!(sanitize_filename("a\\b\\c.txt", "f"), "c.txt");
    }

    #[test]
    fn sanitize_replaces_illegal() {
        assert_eq!(sanitize_filename("a<b>c:d\"e|f?g*h.txt", "f"), "a_b_c_d_e_f_g_h.txt");
        assert_eq!(sanitize_filename("tab\there.txt", "f"), "tab_here.txt");
    }

    #[test]
    fn sanitize_keeps_unicode() {
        assert_eq!(sanitize_filename("Café 🎉.HEIC", "f"), "Café 🎉.HEIC");
    }

    #[test]
    fn sanitize_reserved_windows_names() {
        assert_eq!(sanitize_filename("CON.txt", "f"), "_CON.txt");
        assert_eq!(sanitize_filename("nul", "f"), "_nul");
        assert_eq!(sanitize_filename("com1.log", "f"), "_com1.log");
        assert_eq!(sanitize_filename("console.txt", "f"), "console.txt");
    }

    #[test]
    fn sanitize_trailing_dots_spaces() {
        assert_eq!(sanitize_filename("file. . ", "f"), "file");
    }

    #[test]
    fn sanitize_truncates_long() {
        let raw = format!("{}.jpg", "é".repeat(300));
        let out = sanitize_filename(&raw, "f");
        assert!(out.len() <= 200, "len {}", out.len());
        assert!(out.ends_with(".jpg"));
    }

    #[test]
    fn sanitize_empty_uses_fallback() {
        assert_eq!(sanitize_filename("", "fallback"), "fallback");
        assert_eq!(sanitize_filename("...", "fallback"), "fallback");
        assert_eq!(sanitize_filename("dir/", "fallback"), "fallback");
    }

    #[test]
    fn claim_unique_dedupes() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.png"), b"x").unwrap();
        assert_eq!(claim_unique_path(d.path(), "a.png").unwrap(), d.path().join("a (1).png"));
        assert_eq!(claim_unique_path(d.path(), "a.png").unwrap(), d.path().join("a (2).png"));
    }

    #[test]
    fn claim_unique_free_name_is_kept() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(claim_unique_path(d.path(), "b.png").unwrap(), d.path().join("b.png"));
    }

    #[test]
    fn claim_unique_no_extension() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("notes"), b"x").unwrap();
        assert_eq!(claim_unique_path(d.path(), "notes").unwrap(), d.path().join("notes (1)"));
    }

    #[test]
    fn claim_unique_concurrent() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().to_path_buf();
        let handles: Vec<_> = (0..10)
            .map(|_| {
                let dir = dir.clone();
                std::thread::spawn(move || claim_unique_path(&dir, "x.jpg").unwrap())
            })
            .collect();
        let mut paths: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), 10);
    }

    #[tokio::test]
    async fn save_stream_writes_bytes_and_creates_dir() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("From iPhone");
        let chunks: Vec<Result<Bytes, std::io::Error>> =
            vec![Ok(Bytes::from("ab")), Ok(Bytes::from("cd")), Ok(Bytes::from("ef"))];
        let saved = save_stream(&dir, "x.txt", stream::iter(chunks)).await.unwrap();
        assert_eq!(saved.name, "x.txt");
        assert_eq!(saved.size, 6);
        assert_eq!(std::fs::read(&saved.path).unwrap(), b"abcdef");
        assert_eq!(names_in(&dir), vec!["x.txt"]);
    }

    #[tokio::test]
    async fn save_stream_same_name_twice() {
        let d = tempfile::tempdir().unwrap();
        let one = || stream::iter(vec![Ok::<_, std::io::Error>(Bytes::from("1"))]);
        save_stream(d.path(), "a.png", one()).await.unwrap();
        let second = save_stream(d.path(), "a.png", one()).await.unwrap();
        assert_eq!(second.name, "a (1).png");
    }

    #[tokio::test]
    async fn save_stream_error_cleans_up() {
        let d = tempfile::tempdir().unwrap();
        let chunks: Vec<Result<Bytes, std::io::Error>> = vec![
            Ok(Bytes::from("partial")),
            Err(std::io::Error::other("phone went away")),
        ];
        assert!(save_stream(d.path(), "x.mov", stream::iter(chunks)).await.is_err());
        assert!(names_in(d.path()).is_empty(), "left: {:?}", names_in(d.path()));
    }
}

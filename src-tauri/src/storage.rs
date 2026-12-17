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

pub fn target_dir(desktop: &Path) -> PathBuf {
    desktop.join("From iPhone")
}

const MAX_NAME_BYTES: usize = 200;
const RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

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

    let result: std::io::Result<u64> = async {
        let mut file = tokio::fs::File::create(&partial).await?;
        let mut size = 0u64;
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(std::io::Error::other)?;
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
    let name = sanitize_filename(raw_name, &fallback);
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

//! Laptop -> iPhone: files the user dropped on the Transfer window, offered to the
//! phone at a secret, short-lived link (`/s/<id>`) that the "Send to iPhone" QR code
//! opens in Safari. One share at a time: a new share replaces the old one, and each
//! ends after SHARE_TTL. Closing the sheet doesn't end it (a stray click outside the
//! sheet shouldn't break a code the phone is about to open).

use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const SHARE_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SharedFile {
    pub name: String,
    #[serde(skip)]
    pub path: PathBuf,
    pub size: u64,
}

struct Share {
    id: String,
    files: Vec<SharedFile>,
    expires: Instant,
}

#[derive(Default)]
pub struct Outbox {
    share: Mutex<Option<Share>>,
}

impl Outbox {
    /// Offers `paths` (files only; folders and missing paths are skipped) and returns
    /// the share id, replacing any earlier share. None if nothing could be offered.
    pub fn offer(&self, paths: &[PathBuf], ttl: Duration) -> Option<(String, Vec<SharedFile>)> {
        let files: Vec<SharedFile> = paths
            .iter()
            .filter_map(|p| {
                let meta = std::fs::metadata(p).ok().filter(|m| m.is_file())?;
                let name = p.file_name()?.to_string_lossy().into_owned();
                Some(SharedFile { name, path: p.clone(), size: meta.len() })
            })
            .collect();
        if files.is_empty() {
            return None;
        }
        let id = uuid::Uuid::new_v4().simple().to_string();
        *self.share.lock().unwrap() = Some(Share { id: id.clone(), files: files.clone(), expires: Instant::now() + ttl });
        Some((id, files))
    }

    pub fn clear(&self) {
        *self.share.lock().unwrap() = None;
    }


    /// The files of share `id`, if it's the current one and hasn't expired.
    pub fn files(&self, id: &str) -> Option<Vec<SharedFile>> {
        let mut guard = self.share.lock().unwrap();
        let share = guard.as_ref()?;
        if Instant::now() >= share.expires {
            *guard = None;
            return None;
        }
        crate::auth::token_matches(&share.id, Some(id)).then(|| share.files.clone())
    }
}

pub fn content_type(name: &str) -> &'static str {
    let mime = crate::history::mime_for(name);
    if mime == "application/octet-stream" { "application/octet-stream" } else { mime }
}

fn is_photo(name: &str) -> bool {
    matches!(content_type(name), "image/jpeg" | "image/png" | "image/gif" | "image/webp" | "image/heic" | "image/heif")
}

fn is_video(name: &str) -> bool {
    content_type(name).starts_with("video/")
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn size_label(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    match bytes {
        b if b < 1024 => format!("{b} B"),
        b if (b as f64) < MB => format!("{:.0} KB", b as f64 / 1024.0),
        b if (b as f64) < 1024.0 * MB => format!("{:.1} MB", b as f64 / MB),
        b => format!("{:.2} GB", b as f64 / (1024.0 * MB)),
    }
}

/// The page Safari shows on the iPhone.
pub fn page(laptop: &str, id: &str, files: &[SharedFile]) -> String {
    let mut items = String::new();
    for (i, f) in files.iter().enumerate() {
        let src = format!("/s/{id}/{i}");
        let name = escape(&f.name);
        let media = if is_photo(&f.name) {
            format!(r#"<img src="{src}" alt="{name}">"#)
        } else if is_video(&f.name) {
            format!(r#"<video src="{src}" controls playsinline preload="metadata"></video>"#)
        } else {
            String::new()
        };
        let hint = if is_photo(&f.name) {
            "Press and hold the photo, then tap <b>Save to Photos</b>."
        } else if is_video(&f.name) {
            "Tap <b>Download</b>, then in Files tap Share › <b>Save Video</b>."
        } else {
            "Tap <b>Download</b>; it goes to Files › Downloads."
        };
        items.push_str(&format!(
            r#"<li>{media}<div class="row"><div class="meta"><b>{name}</b><span>{size}</span></div><a class="btn" href="{src}?download=1" download="{name}">Download</a></div><p class="hint">{hint}</p></li>"#,
            size = size_label(f.size),
        ));
    }
    PAGE.replace("{{LAPTOP}}", &escape(laptop))
        .replace("{{COUNT}}", &if files.len() == 1 { "1 file".into() } else { format!("{} files", files.len()) })
        .replace("{{ITEMS}}", &items)
}

pub const EXPIRED_PAGE: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Transfer</title><style>body{font:17px -apple-system,system-ui,sans-serif;margin:0;min-height:100vh;display:grid;place-items:center;text-align:center;padding:24px;box-sizing:border-box;color:#1c1c22;background:#f6f6fa}@media(prefers-color-scheme:dark){body{color:#ececf2;background:#111116}}p{color:#8a8a96;max-width:300px}</style></head><body><div><h2>This link has ended</h2><p>On your laptop, drop the files on Transfer again and scan the new code.</p></div></body></html>"#;

const PAGE: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>From {{LAPTOP}}</title>
<style>
:root{--bg:#f6f6fa;--card:#fff;--text:#1c1c22;--muted:#8a8a96;--accent:#5b5bd6;--line:rgba(0,0,0,.06)}
@media(prefers-color-scheme:dark){:root{--bg:#111116;--card:#1c1c23;--text:#ececf2;--muted:#8d8d9a;--accent:#8b8bf0;--line:rgba(255,255,255,.07)}}
*{box-sizing:border-box}body{margin:0;font:16px/1.4 -apple-system,system-ui,sans-serif;background:var(--bg);color:var(--text);padding:28px 16px 40px}
header{max-width:520px;margin:0 auto 18px}h1{font-size:26px;margin:0 0 2px;letter-spacing:-.02em}header p{margin:0;color:var(--muted)}
ul{list-style:none;margin:0 auto;padding:0;max-width:520px;display:grid;gap:14px}
li{background:var(--card);border-radius:18px;overflow:hidden;box-shadow:0 1px 0 var(--line),0 6px 24px rgba(0,0,0,.05)}
img,video{display:block;width:100%;max-height:70vh;object-fit:contain;background:#000}
.row{display:flex;align-items:center;gap:12px;padding:12px 14px 4px}.meta{flex:1;min-width:0}.meta b{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.meta span{color:var(--muted);font-size:14px}
.btn{flex:none;background:var(--accent);color:#fff;text-decoration:none;font-weight:600;padding:10px 16px;border-radius:999px}
.hint{margin:0;padding:4px 14px 14px;color:var(--muted);font-size:14px}
</style></head><body><header><h1>From {{LAPTOP}}</h1><p>{{COUNT}} · this link works for 15 minutes</p></header><ul>{{ITEMS}}</ul></body></html>"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_skips_missing_and_folders_and_replaces_old_share() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.jpg");
        std::fs::write(&a, b"123").unwrap();
        let o = Outbox::default();
        assert!(o.offer(&[d.path().join("nope")], SHARE_TTL).is_none());
        let (first, _) = o.offer(&[a.clone()], SHARE_TTL).unwrap();
        let (id, files) = o.offer(&[a.clone(), d.path().to_path_buf(), d.path().join("nope")], SHARE_TTL).unwrap();
        assert_eq!(files, vec![SharedFile { name: "a.jpg".into(), path: a, size: 3 }]);
        assert_eq!(id.len(), 32);
        assert!(o.files(&first).is_none(), "old link stops working");
        assert_eq!(o.files(&id).unwrap().len(), 1);
        o.clear();
        assert!(o.files(&id).is_none());
    }

    #[test]
    fn share_expires() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.pdf");
        std::fs::write(&a, b"x").unwrap();
        let o = Outbox::default();
        let (id, _) = o.offer(&[a], Duration::from_millis(0)).unwrap();
        assert!(o.files(&id).is_none());
    }

    #[test]
    fn page_lists_files_and_escapes_names() {
        let files = vec![
            SharedFile { name: "IMG_1.JPG".into(), path: "x".into(), size: 2_400_000 },
            SharedFile { name: "<b>notes</b>.pdf".into(), path: "y".into(), size: 900 },
        ];
        let html = page("ThinkPad", "abc", &files);
        assert!(html.contains("From ThinkPad"));
        assert!(html.contains("2 files"));
        assert!(html.contains(r#"<img src="/s/abc/0""#));
        assert!(html.contains("Save to Photos"));
        assert!(html.contains("&lt;b&gt;notes&lt;/b&gt;.pdf"));
        assert!(!html.contains("<b>notes</b>"));
        assert!(html.contains(r#"href="/s/abc/1?download=1""#));
    }
}

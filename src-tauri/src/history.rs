//! Persistent timeline (SQLite). Only the Rust side writes to it.

use rusqlite::{Connection, params};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    /// "file" | "text" | "url" | "failed"
    pub kind: String,
    pub name: String,
    pub path: Option<String>,
    pub size: u64,
    pub mime: String,
    /// Unix ms.
    pub created_at: i64,
    pub batch_id: Option<String>,
    /// "ok" | "failed" | "missing"
    pub status: String,
    pub text: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Filter {
    All,
    Photos,
    Videos,
    Docs,
    Text,
}

pub fn mime_for(name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "heic" => "image/heic",
        "heif" => "image/heif",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "dng" => "image/x-adobe-dng",
        "mov" => "video/quicktime",
        "mp4" | "m4v" => "video/mp4",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "zip" => "application/zip",
        "m4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        _ => "application/octet-stream",
    }
}

const COLUMNS: &str = "id, kind, name, path, size, mime, created_at, batch_id, status, text";

fn row_to_item(r: &rusqlite::Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: r.get(0)?,
        kind: r.get(1)?,
        name: r.get(2)?,
        path: r.get(3)?,
        size: r.get::<_, i64>(4)? as u64,
        mime: r.get(5)?,
        created_at: r.get(6)?,
        batch_id: r.get(7)?,
        status: r.get(8)?,
        text: r.get(9)?,
    })
}

fn filter_sql(filter: Filter) -> &'static str {
    match filter {
        Filter::All => "1",
        Filter::Photos => "kind = 'file' AND mime LIKE 'image/%'",
        Filter::Videos => "kind = 'file' AND mime LIKE 'video/%'",
        Filter::Docs => "kind = 'file' AND mime NOT LIKE 'image/%' AND mime NOT LIKE 'video/%'",
        Filter::Text => "kind IN ('text', 'url')",
    }
}

pub struct History {
    conn: Mutex<Connection>,
}

impl History {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS items (
                 id TEXT PRIMARY KEY,
                 kind TEXT NOT NULL,
                 name TEXT NOT NULL,
                 path TEXT,
                 size INTEGER NOT NULL DEFAULT 0,
                 mime TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 batch_id TEXT,
                 status TEXT NOT NULL,
                 text TEXT
             );
             CREATE INDEX IF NOT EXISTS items_created ON items(created_at DESC);",
        )?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn insert(&self, item: &Item) -> rusqlite::Result<()> {
        self.conn.lock().unwrap().execute(
            &format!("INSERT OR REPLACE INTO items ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"),
            params![
                item.id, item.kind, item.name, item.path, item.size as i64, item.mime,
                item.created_at, item.batch_id, item.status, item.text
            ],
        )?;
        Ok(())
    }

    /// Newest first. `before` is an exclusive `created_at` cursor.
    pub fn list(&self, before: Option<i64>, filter: Filter, limit: u32) -> rusqlite::Result<Vec<Item>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT {COLUMNS} FROM items WHERE created_at < ?1 AND {} ORDER BY created_at DESC LIMIT ?2",
            filter_sql(filter)
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![before.unwrap_or(i64::MAX), limit], row_to_item)?;
        rows.collect()
    }

    /// Case-insensitive substring match on name and text. Newest first.
    pub fn search(&self, q: &str, limit: u32) -> rusqlite::Result<Vec<Item>> {
        let escaped = q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        let pattern = format!("%{escaped}%");
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM items
             WHERE name LIKE ?1 ESCAPE '\\' OR text LIKE ?1 ESCAPE '\\'
             ORDER BY created_at DESC LIMIT ?2"
        ))?;
        let rows = stmt.query_map(params![pattern, limit], row_to_item)?;
        rows.collect()
    }

    /// Points items at files that were moved (old path -> new path); the name follows
    /// the new file name, and the item is "ok" again. Returns how many items changed.
    pub fn relocate(&self, moved: &[(PathBuf, PathBuf)]) -> rusqlite::Result<u32> {
        let conn = self.conn.lock().unwrap();
        let mut changed = 0;
        for (old, new) in moved {
            let name = new.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            changed += conn.execute(
                "UPDATE items SET path = ?1, name = ?2, status = 'ok' WHERE path = ?3",
                params![new.to_string_lossy(), name, old.to_string_lossy()],
            )? as u32;
        }
        Ok(changed)
    }

    /// Marks the items sent in share `batch` as opened on the iPhone. Returns how many changed.
    pub fn mark_opened(&self, batch: &str) -> rusqlite::Result<usize> {
        self.conn.lock().unwrap().execute(
            "UPDATE items SET text = 'opened' WHERE kind = 'sent' AND batch_id = ?1 AND text IS NULL",
            params![batch],
        )
    }

    /// Empties the timeline ("Clear history"). Files on disk are not touched.
    pub fn clear(&self) -> rusqlite::Result<()> {
        self.conn.lock().unwrap().execute("DELETE FROM items", []).map(|_| ())
    }

    /// Deletes items whose file was deleted (or moved out of) the folder, so the
    /// timeline mirrors the folder. Failed uploads (no file) stay. Returns the removed ids.
    pub fn remove_missing(&self) -> rusqlite::Result<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let gone: Vec<String> = {
            // Sent items point at the user's own files elsewhere; they stay until cleared.
            let mut stmt = conn.prepare("SELECT id, path FROM items WHERE path IS NOT NULL AND kind != 'sent'")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            rows.filter_map(Result::ok)
                .filter(|(_, p)| !Path::new(p).exists())
                .map(|(id, _)| id)
                .collect()
        };
        for id in &gone {
            conn.execute("DELETE FROM items WHERE id = ?1", params![id])?;
        }
        Ok(gone)
    }

    /// Flags "ok" file items whose file no longer exists. Returns how many changed.
    pub fn mark_missing(&self) -> rusqlite::Result<u32> {
        let conn = self.conn.lock().unwrap();
        let gone: Vec<String> = {
            let mut stmt = conn.prepare("SELECT id, path FROM items WHERE status = 'ok' AND path IS NOT NULL")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            rows.filter_map(Result::ok)
                .filter(|(_, p)| !Path::new(p).exists())
                .map(|(id, _)| id)
                .collect()
        };
        for id in &gone {
            conn.execute("UPDATE items SET status = 'missing' WHERE id = ?1", params![id])?;
        }
        Ok(gone.len() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, kind: &str, name: &str, at: i64) -> Item {
        Item {
            id: id.into(),
            kind: kind.into(),
            name: name.into(),
            path: None,
            size: 1,
            mime: mime_for(name).into(),
            created_at: at,
            batch_id: None,
            status: "ok".into(),
            text: None,
        }
    }

    fn db() -> (tempfile::TempDir, History) {
        let d = tempfile::tempdir().unwrap();
        let h = History::open(&d.path().join("history.db")).unwrap();
        (d, h)
    }

    #[test]
    fn sent_items_survive_missing_files_and_can_be_marked_opened() {
        let (_d, h) = db();
        let mut s = item("s", "sent", "IMG.png", 1);
        s.path = Some("C:/nowhere/IMG.png".into());
        s.batch_id = Some("share1".into());
        h.insert(&s).unwrap();
        assert!(h.remove_missing().unwrap().is_empty());
        assert_eq!(h.mark_opened("share1").unwrap(), 1);
        assert_eq!(h.mark_opened("share1").unwrap(), 0, "only once");
        assert_eq!(h.list(None, Filter::All, 10).unwrap()[0].text.as_deref(), Some("opened"));
    }

    #[test]
    fn clear_empties_history_but_keeps_files() {
        let (d, h) = db();
        let f = d.path().join("a.png");
        std::fs::write(&f, b"x").unwrap();
        let mut a = item("a", "file", "a.png", 1);
        a.path = Some(f.to_string_lossy().into());
        h.insert(&a).unwrap();
        h.insert(&item("s", "sent", "b.pdf", 2)).unwrap();
        h.clear().unwrap();
        assert!(h.list(None, Filter::All, 10).unwrap().is_empty());
        assert!(f.exists());
    }

    #[test]
    fn remove_missing_drops_deleted_files_only() {
        let (d, h) = db();
        let kept = d.path().join("kept.png");
        std::fs::write(&kept, b"x").unwrap();
        let mut a = item("a", "file", "kept.png", 1);
        a.path = Some(kept.to_string_lossy().into());
        let mut b = item("b", "file", "gone.png", 2);
        b.path = Some(d.path().join("gone.png").to_string_lossy().into());
        let mut c = item("c", "failed", "big.mov", 3);
        c.status = "failed".into();
        for i in [&a, &b, &c] {
            h.insert(i).unwrap();
        }
        assert_eq!(h.remove_missing().unwrap(), vec!["b".to_string()]);
        let ids: Vec<String> = h.list(None, Filter::All, 10).unwrap().into_iter().map(|i| i.id).collect();
        assert_eq!(ids, vec!["c".to_string(), "a".to_string()]);
    }

    #[test]
    fn relocate_updates_paths_and_revives_missing() {
        let (d, h) = db();
        let new_file = d.path().join("IMG_1.PNG");
        std::fs::write(&new_file, b"x").unwrap();
        let mut a = item("a", "file", "IMG_1.PNG", 1);
        a.path = Some("C:/old/IMG_1.PNG".into());
        a.status = "missing".into();
        let mut b = item("b", "file", "other.pdf", 2);
        b.path = Some("C:/elsewhere/other.pdf".into());
        h.insert(&a).unwrap();
        h.insert(&b).unwrap();

        let moved = vec![(PathBuf::from("C:/old/IMG_1.PNG"), new_file.clone())];
        assert_eq!(h.relocate(&moved).unwrap(), 1);
        let items = h.list(None, Filter::All, 10).unwrap();
        let a2 = items.iter().find(|i| i.id == "a").unwrap();
        assert_eq!(a2.path.as_deref(), Some(new_file.to_string_lossy().as_ref()));
        assert_eq!(a2.name, "IMG_1.PNG");
        assert_eq!(a2.status, "ok");
        assert_eq!(items.iter().find(|i| i.id == "b").unwrap().path.as_deref(), Some("C:/elsewhere/other.pdf"));
    }

    #[test]
    fn mime_examples() {
        assert_eq!(mime_for("IMG_1.HEIC"), "image/heic");
        assert_eq!(mime_for("a.jpg"), "image/jpeg");
        assert_eq!(mime_for("clip.MOV"), "video/quicktime");
        assert_eq!(mime_for("doc.pdf"), "application/pdf");
        assert_eq!(mime_for("noext"), "application/octet-stream");
    }

    #[test]
    fn insert_then_list_newest_first() {
        let (_d, h) = db();
        h.insert(&item("1", "file", "a.png", 100)).unwrap();
        h.insert(&item("2", "file", "b.png", 200)).unwrap();
        let ids: Vec<_> = h.list(None, Filter::All, 10).unwrap().into_iter().map(|i| i.id).collect();
        assert_eq!(ids, vec!["2", "1"]);
    }

    #[test]
    fn survives_reopen() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("history.db");
        History::open(&p).unwrap().insert(&item("1", "file", "a.png", 1)).unwrap();
        assert_eq!(History::open(&p).unwrap().list(None, Filter::All, 10).unwrap().len(), 1);
    }

    #[test]
    fn filters_by_type() {
        let (_d, h) = db();
        h.insert(&item("p", "file", "a.heic", 1)).unwrap();
        h.insert(&item("v", "file", "b.mov", 2)).unwrap();
        h.insert(&item("d", "file", "c.pdf", 3)).unwrap();
        h.insert(&item("t", "text", "Text 1.txt", 4)).unwrap();
        h.insert(&item("u", "url", "Link 1.txt", 5)).unwrap();
        let ids = |f| h.list(None, f, 10).unwrap().into_iter().map(|i| i.id).collect::<Vec<_>>();
        assert_eq!(ids(Filter::Photos), vec!["p"]);
        assert_eq!(ids(Filter::Videos), vec!["v"]);
        assert_eq!(ids(Filter::Docs), vec!["d"]);
        assert_eq!(ids(Filter::Text), vec!["u", "t"]);
    }

    #[test]
    fn paginates_with_before() {
        let (_d, h) = db();
        for i in 1..=5 {
            h.insert(&item(&i.to_string(), "file", "x.png", i * 10)).unwrap();
        }
        let page = h.list(Some(30), Filter::All, 10).unwrap();
        assert_eq!(page.iter().map(|i| i.created_at).collect::<Vec<_>>(), vec![20, 10]);
    }

    #[test]
    fn search_name_and_text() {
        let (_d, h) = db();
        h.insert(&item("1", "file", "Holiday_Beach.HEIC", 1)).unwrap();
        let mut t = item("2", "url", "Link 1.txt", 2);
        t.text = Some("https://example.com/recipes".into());
        h.insert(&t).unwrap();
        assert_eq!(h.search("beach", 10).unwrap()[0].id, "1");
        assert_eq!(h.search("RECIPES", 10).unwrap()[0].id, "2");
        assert!(h.search("nothing", 10).unwrap().is_empty());
        // LIKE wildcards in the query are literal.
        assert!(h.search("%", 10).unwrap().is_empty());
    }

    #[test]
    fn mark_missing_flags_deleted_files() {
        let (d, h) = db();
        let present = d.path().join("here.png");
        std::fs::write(&present, b"x").unwrap();
        let mut a = item("a", "file", "here.png", 1);
        a.path = Some(present.to_string_lossy().into());
        let mut b = item("b", "file", "gone.png", 2);
        b.path = Some(d.path().join("gone.png").to_string_lossy().into());
        h.insert(&a).unwrap();
        h.insert(&b).unwrap();
        assert_eq!(h.mark_missing().unwrap(), 1);
        let all = h.list(None, Filter::All, 10).unwrap();
        assert_eq!(all.iter().find(|i| i.id == "b").unwrap().status, "missing");
        assert_eq!(all.iter().find(|i| i.id == "a").unwrap().status, "ok");
    }
}

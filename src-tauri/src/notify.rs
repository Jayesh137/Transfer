//! Coalesces bursts of arrivals into one notification.

use crate::storage::SavedFile;
use std::sync::Arc;
use std::time::Duration;

use std::sync::mpsc::{self, RecvTimeoutError, Sender};

pub fn batch_message(files: &[SavedFile]) -> String {
    match files {
        [one] => format!("{} from iPhone", one.name),
        many => format!("{} files from iPhone", many.len()),
    }
}

pub type Flush = Arc<dyn Fn(Vec<SavedFile>) + Send + Sync>;

/// Debounce: `flush` runs once, `window` after the last `push`, with everything pushed since.
/// Runs on its own thread so it works with or without an async runtime; ends when dropped.
pub struct Batcher {
    tx: Sender<SavedFile>,
}

impl Batcher {
    pub fn new(window: Duration, flush: Flush) -> Self {
        let (tx, rx) = mpsc::channel::<SavedFile>();
        std::thread::spawn(move || {
            while let Ok(first) = rx.recv() {
                let mut batch = vec![first];
                loop {
                    match rx.recv_timeout(window) {
                        Ok(f) => batch.push(f),
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => {
                            flush(batch);
                            return;
                        }
                    }
                }
                flush(batch);
            }
        });
        Self { tx }
    }

    pub fn push(&self, f: SavedFile) {
        let _ = self.tx.send(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::time::Instant;

    fn file(name: &str) -> SavedFile {
        SavedFile { name: name.into(), path: PathBuf::from(name), size: 1, at: 0 }
    }

    #[test]
    fn batch_message_one_and_many() {
        assert_eq!(batch_message(&[file("IMG_1.HEIC")]), "IMG_1.HEIC from iPhone");
        assert_eq!(batch_message(&[file("a"), file("b"), file("c")]), "3 files from iPhone");
    }

    type Log = Arc<Mutex<Vec<(Instant, usize)>>>;

    fn recorder() -> (Log, Flush) {
        let log: Log = Arc::default();
        let l = log.clone();
        (log, Arc::new(move |files: Vec<SavedFile>| l.lock().unwrap().push((Instant::now(), files.len()))))
    }

    #[test]
    fn batcher_coalesces() {
        let (log, flush) = recorder();
        let b = Batcher::new(Duration::from_millis(100), flush);
        let mut last_push = Instant::now();
        for i in 0..3 {
            std::thread::sleep(Duration::from_millis(20));
            last_push = Instant::now();
            b.push(file(&i.to_string()));
        }
        std::thread::sleep(Duration::from_millis(400));
        let log = log.lock().unwrap();
        assert_eq!(log.len(), 1, "{log:?}");
        assert_eq!(log[0].1, 3);
        // The flush waits a full window after the last push (allow a little clock slack).
        assert!(log[0].0.duration_since(last_push) >= Duration::from_millis(90), "{log:?}");
    }

    #[test]
    fn batcher_separates_bursts() {
        let (log, flush) = recorder();
        let b = Batcher::new(Duration::from_millis(100), flush);
        b.push(file("a"));
        std::thread::sleep(Duration::from_millis(300));
        b.push(file("b"));
        b.push(file("c"));
        std::thread::sleep(Duration::from_millis(300));
        let sizes: Vec<usize> = log.lock().unwrap().iter().map(|(_, n)| *n).collect();
        assert_eq!(sizes, vec![1, 2]);
    }
}

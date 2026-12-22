#![allow(clippy::unwrap_used, reason = "a failed step should fail the test")]

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

struct Watched {
    dir: PathBuf,
    file: PathBuf,
    events: Receiver<()>,
    _watcher: notify::RecommendedWatcher,
}

impl Watched {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("mddog-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let file = dir.join("doc.md");
        let (tx, events) = mpsc::channel();
        let watcher = mddog::watch::spawn(&file, move || {
            let _ = tx.send(());
        })
        .expect("watcher");
        std::fs::write(&file, "# one\n").unwrap();
        events.recv_timeout(Duration::from_secs(10)).expect("no event for the first write");
        while events.recv_timeout(Duration::from_millis(300)).is_ok() {}
        Self { dir, file, events, _watcher: watcher }
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn d4_watch_rename() {
    let w = Watched::new("watch");
    let tmp = w.dir.join(".doc.md.swp");
    std::fs::write(&tmp, "# two\n").unwrap();
    let start = Instant::now();
    std::fs::rename(&tmp, &w.file).unwrap();
    w.events.recv_timeout(Duration::from_millis(500)).expect("no event for a write-then-rename save");
    let elapsed = start.elapsed();
    assert!(elapsed < Duration::from_millis(200), "event after {elapsed:?}");
}

#[test]
fn reading_the_file_is_no_change() {
    let w = Watched::new("watch-read");
    std::fs::read(&w.file).unwrap();
    let fired = w.events.recv_timeout(Duration::from_millis(300)).is_ok();
    assert!(!fired, "a read of the file counted as a change");
}

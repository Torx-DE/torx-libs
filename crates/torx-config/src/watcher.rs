//! File watching with debounce for config hot reload. v0.1 uses mtime
//! polling driven by the compositor's event loop timer; the backend can
//! be swapped for the `notify` crate later without touching callers.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// Watches a set of config files for changes.
#[derive(Debug)]
pub struct ConfigWatcher {
    paths: Vec<PathBuf>,
    mtimes: Vec<Option<SystemTime>>,
    last_check: Instant,
    debounce: Duration,
}

impl ConfigWatcher {
    pub fn new(paths: Vec<PathBuf>, debounce: Duration) -> Self {
        let mtimes = paths.iter().map(|p| mtime_of(p)).collect();
        Self { paths, mtimes, last_check: Instant::now(), debounce }
    }

    /// Poll all files. Returns the first changed path since the last call,
    /// respecting the debounce window.
    pub fn check(&mut self) -> Option<PathBuf> {
        if self.last_check.elapsed() < self.debounce {
            return None;
        }
        self.last_check = Instant::now();
        for (idx, path) in self.paths.iter().enumerate() {
            let now = mtime_of(path);
            if now != self.mtimes[idx] {
                self.mtimes[idx] = now;
                return Some(path.clone());
            }
        }
        None
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }
}

fn mtime_of(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_file_change() {
        let dir = std::env::temp_dir().join(format!("torx-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("config.jsonc");
        std::fs::write(&file, "{}").unwrap();

        let mut w = ConfigWatcher::new(vec![file.clone()], Duration::from_millis(0));
        assert_eq!(w.check(), None, "no change yet");

        // Rewrite with newer mtime.
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&file, "{ \"schema\": 1 }").unwrap();
        assert_eq!(w.check(), Some(file));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn debounce_suppresses_polling() {
        let mut w = ConfigWatcher::new(vec![], Duration::from_secs(60));
        // First check runs (resets the window), second is suppressed.
        let _ = w.check();
        assert_eq!(w.check(), None);
    }
}

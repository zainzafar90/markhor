use std::collections::{HashMap, HashSet};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::worktree::walk::walk;

const MEASURE_CAP: Duration = Duration::from_secs(5);
const FRESH_FOR: Duration = Duration::from_secs(600);

#[derive(Clone, Copy)]
enum Entry {
    Measuring,
    Done {
        bytes: u64,
        approx: bool,
        at: Instant,
    },
}

/* sizes measured off the request path, kept 10 minutes */
#[derive(Clone, Default)]
pub struct SizeCache {
    entries: Arc<Mutex<HashMap<String, Entry>>>,
}

impl SizeCache {
    /* (bytes, approximate) when a fresh count exists */
    pub fn lookup(&self, path: &str) -> Option<(u64, bool)> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());

        match entries.get(path) {
            Some(Entry::Done { bytes, approx, at }) if at.elapsed() < FRESH_FOR => {
                Some((*bytes, *approx))
            }
            _ => None,
        }
    }

    /* starts one measurement unless a fresh or running one exists */
    pub fn request(&self, path: &str) {
        {
            let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());

            match entries.get(path) {
                Some(Entry::Measuring) => return,
                Some(Entry::Done { at, .. }) if at.elapsed() < FRESH_FOR => return,
                _ => {}
            }

            entries.insert(path.to_owned(), Entry::Measuring);
        }

        let cache = self.clone();
        let owned = path.to_owned();

        tokio::task::spawn_blocking(move || {
            let (bytes, approx) = measure(Path::new(&owned), MEASURE_CAP);
            let mut entries = cache.entries.lock().unwrap_or_else(|e| e.into_inner());

            entries.insert(
                owned,
                Entry::Done {
                    bytes,
                    approx,
                    at: Instant::now(),
                },
            );
        });
    }
}

/* disk blocks used, hardlinks counted once; approx when the cap hit */
pub fn measure(root: &Path, cap: Duration) -> (u64, bool) {
    let mut total = 0u64;
    let mut linked: HashSet<(u64, u64)> = HashSet::new();
    let complete = walk(
        root,
        Instant::now() + cap,
        |_| false,
        |meta| {
            if meta.is_dir() {
                return;
            }

            if meta.nlink() > 1 && !linked.insert((meta.dev(), meta.ino())) {
                return;
            }

            total += meta.blocks() * 512;
        },
    );

    (total, !complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hardlink_counts_once_and_a_zero_cap_is_approximate() {
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(dir.path().join("a"), vec![1u8; 100_000]).unwrap();

        let (single, approx) = measure(dir.path(), Duration::from_secs(5));

        std::fs::hard_link(dir.path().join("a"), dir.path().join("b")).unwrap();

        let (linked, _) = measure(dir.path(), Duration::from_secs(5));

        assert!(!approx && single > 0);
        assert_eq!(single, linked);
        assert!(measure(dir.path(), Duration::ZERO).1);
    }
}

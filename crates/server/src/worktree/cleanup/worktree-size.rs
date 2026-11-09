use std::collections::{HashMap, HashSet};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use tokio::sync::Semaphore;

use crate::worktree::stale::newest_file_change;
use crate::worktree::walk::walk;

const MEASURE_CAP: Duration = Duration::from_secs(5);
const FRESH_FOR: Duration = Duration::from_secs(600);
const MEASURE_JOBS: usize = 2;

#[derive(Clone, Copy)]
enum Entry {
    Measuring,
    Done {
        bytes: u64,
        approx: bool,
        changed: Option<i64>,
        at: Instant,
    },
}

/* measure outside requests; cache for ten minutes */
#[derive(Clone)]
pub struct SizeCache {
    entries: Arc<Mutex<HashMap<String, Entry>>>,
    jobs: Arc<Semaphore>,
}

impl Default for SizeCache {
    fn default() -> Self {
        Self {
            entries: Arc::default(),
            jobs: Arc::new(Semaphore::new(MEASURE_JOBS)),
        }
    }
}

impl SizeCache {
    /* (bytes, approximate) when a fresh count exists */
    pub fn lookup(&self, path: &str) -> Option<(u64, bool)> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());

        match entries.get(path) {
            Some(Entry::Done {
                bytes, approx, at, ..
            }) if at.elapsed() < FRESH_FOR => Some((*bytes, *approx)),
            _ => None,
        }
    }

    /* newest file change, unix seconds */
    pub fn changed(&self, path: &str) -> Option<i64> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());

        match entries.get(path) {
            Some(Entry::Done { changed, at, .. }) if at.elapsed() < FRESH_FOR => *changed,
            _ => None,
        }
    }

    /* skip measurement when fresh or already running */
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

        tokio::spawn(async move {
            let permit = cache.jobs.clone().acquire_owned().await;

            if permit.is_err() {
                cache
                    .entries
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&owned);

                return;
            }

            let path = owned.clone();
            let result = tokio::task::spawn_blocking(move || {
                let (bytes, approx) = measure(Path::new(&path), MEASURE_CAP);

                (bytes, approx, newest_change_seconds(Path::new(&path)))
            })
            .await;
            let mut entries = cache.entries.lock().unwrap_or_else(|e| e.into_inner());

            match result {
                Ok((bytes, approx, changed)) => {
                    entries.insert(
                        owned,
                        Entry::Done {
                            bytes,
                            approx,
                            changed,
                            at: Instant::now(),
                        },
                    );
                }
                Err(error) => {
                    entries.remove(&owned);
                    tracing::warn!(%error, "worktree size job failed");
                }
            }
        });
    }
}

fn newest_change_seconds(root: &Path) -> Option<i64> {
    let since = newest_file_change(root).duration_since(UNIX_EPOCH).ok()?;

    i64::try_from(since.as_secs()).ok()
}

/* deduplicate hardlinks; capped block counts are approximate */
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

    #[tokio::test]
    async fn a_measured_tree_reports_its_newest_file_change() {
        let dir = tempfile::tempdir().unwrap();
        let cache = SizeCache::default();
        let path = dir.path().to_str().unwrap();

        std::fs::write(dir.path().join("a"), "a").unwrap();
        cache.request(path);

        tokio::time::timeout(Duration::from_secs(2), async {
            while cache.lookup(path).is_none() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();

        let seconds = cache.changed(path).unwrap();
        let now = UNIX_EPOCH.elapsed().unwrap().as_secs() as i64;

        assert!((now - seconds).abs() < 60);
    }

    #[tokio::test]
    async fn size_jobs_wait_for_the_shared_measurement_budget() {
        let dir = tempfile::tempdir().unwrap();
        let cache = SizeCache::default();
        let permits = cache
            .jobs
            .clone()
            .acquire_many_owned(MEASURE_JOBS as u32)
            .await
            .unwrap();
        let path = dir.path().to_str().unwrap();

        cache.request(path);
        tokio::task::yield_now().await;

        assert!(cache.lookup(path).is_none());
        assert_eq!(cache.jobs.available_permits(), 0);

        drop(permits);

        tokio::time::timeout(Duration::from_secs(2), async {
            while cache.lookup(path).is_none() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();

        assert_eq!(cache.jobs.available_permits(), MEASURE_JOBS);
    }
}

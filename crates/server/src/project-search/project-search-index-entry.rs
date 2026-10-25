use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

/* a bigger file is skipped; one past the memory budget stays on disk */
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/* one index, paths and text together; two fill the total cap */
pub const INDEX_BYTES: usize = 128 * 1024 * 1024;

/* per-file bookkeeping beyond the path and text */
const ENTRY_OVERHEAD: usize = 96;

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: Box<str>,
    pub size: u64,
    pub modified: Option<SystemTime>,
    /* None: over the memory budget, read from disk when searched */
    pub text: Option<Arc<[u8]>>,
}

impl Entry {
    pub fn bytes(&self) -> usize {
        self.path.len() + ENTRY_OVERHEAD + self.text.as_ref().map_or(0, |text| text.len())
    }
}

pub fn metadata_bytes(path: &str) -> usize {
    path.len() + ENTRY_OVERHEAD
}

#[derive(Debug)]
pub struct Index {
    pub entries: Vec<Entry>,
    pub bytes: usize,
    pub uncached: usize,
    /* how long the build or refresh took */
    pub cost: Duration,
    pub built: Instant,
}

impl Index {
    pub fn new(entries: Vec<Entry>, cost: Duration) -> Self {
        let bytes = entries.iter().map(Entry::bytes).sum();
        let uncached = entries.iter().filter(|entry| entry.text.is_none()).count();

        Self {
            entries,
            bytes,
            uncached,
            cost,
            built: Instant::now(),
        }
    }
}

/* shared by the loading threads of one index */
#[derive(Debug)]
pub struct Budget {
    left: AtomicUsize,
}

impl Budget {
    pub fn new(cap: usize) -> Self {
        Self {
            left: AtomicUsize::new(cap),
        }
    }

    pub fn take(&self, bytes: usize) -> bool {
        let mut left = self.left.load(Ordering::Relaxed);

        loop {
            let Some(next) = left.checked_sub(bytes) else {
                return false;
            };

            match self
                .left
                .compare_exchange_weak(left, next, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return true,
                Err(now) => left = now,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_refuses_what_does_not_fit_and_keeps_the_rest() {
        let budget = Budget::new(10);

        assert!(budget.take(6));
        assert!(!budget.take(5));
        assert!(budget.take(4));
        assert!(!budget.take(1));
    }

    #[test]
    fn an_index_counts_path_overhead_and_text_but_not_uncached_text() {
        let cached = Entry {
            path: "a".into(),
            size: 3,
            modified: None,
            text: Some(Arc::from(&b"abc"[..])),
        };
        let bare = Entry {
            path: "bb".into(),
            size: 9,
            modified: None,
            text: None,
        };
        let index = Index::new(vec![cached, bare], Duration::ZERO);

        assert_eq!(index.bytes, 1 + 96 + 3 + 2 + 96);
        assert_eq!(index.uncached, 1);
    }
}

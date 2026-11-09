use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

/* larger files skipped; over-budget ones stay on disk */
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/* index budget; two fill the total cap */
pub const INDEX_BYTES: usize = 128 * 1024 * 1024;

/* per-file bookkeeping beyond the path and text */
const ENTRY_OVERHEAD: usize = 96;

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: Box<str>,
    pub size: u64,
    pub modified: Option<SystemTime>,
    /* None: over budget, read from disk when searched */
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
    /* when the listing began, for new-file checks */
    pub listed_at: SystemTime,
    /* listed but not loaded (binary, oversize), listing order */
    pub skipped: Vec<Box<str>>,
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
            listed_at: SystemTime::now()
                .checked_sub(cost)
                .unwrap_or(SystemTime::UNIX_EPOCH),
            skipped: Vec::new(),
        }
    }
}

/* shared by the loading threads of one index */
#[derive(Debug)]
pub struct Budget {
    left: AtomicUsize,
    deadline: Option<Instant>,
}

impl Budget {
    pub fn new(cap: usize) -> Self {
        Self {
            left: AtomicUsize::new(cap),
            deadline: None,
        }
    }

    pub fn with_deadline(cap: usize, deadline: Instant) -> Self {
        Self {
            deadline: Some(deadline),
            ..Self::new(cap)
        }
    }

    pub fn expired(&self) -> bool {
        self.deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
    }

    pub fn has(&self, bytes: usize) -> bool {
        self.left.load(Ordering::Relaxed) >= bytes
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

use std::sync::{Mutex, PoisonError};

use crate::cache::cache_snapshot::{self, Snapshot};
use crate::ffi::ffi_error::CoreError;

struct Fence {
    epoch: u64,
    revision: u64,
    writes: u64,
}

pub struct CacheStore {
    dir: String,
    fence: Mutex<Fence>,
}

impl CacheStore {
    pub fn new(dir: String) -> Self {
        if !dir.is_empty() {
            crate::cache::cache_parts::sweep(&dir);
        }

        Self {
            dir,
            fence: Mutex::new(Fence {
                epoch: 0,
                revision: 0,
                writes: 0,
            }),
        }
    }

    fn fence(&self) -> std::sync::MutexGuard<'_, Fence> {
        self.fence.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn enabled(&self) -> bool {
        !self.dir.is_empty()
    }

    pub fn begin(&self, epoch: u64) {
        let mut fence = self.fence();

        fence.epoch = epoch;
        fence.revision = 0;
    }

    pub fn load(&self, origin: &str) -> Result<Option<Snapshot>, CoreError> {
        if !self.enabled() {
            return Ok(None);
        }

        let _held = self.fence();

        cache_snapshot::load(&self.dir, origin)
    }

    pub fn save(&self, epoch: u64, revision: u64, snapshot: &Snapshot) -> Result<bool, CoreError> {
        if !self.enabled() {
            return Ok(false);
        }

        let mut fence = self.fence();

        if fence.epoch != epoch || revision <= fence.revision {
            return Ok(false);
        }

        fence.writes += 1;

        let temp = format!("inbox-cache.{epoch}.{}.tmp", fence.writes);

        cache_snapshot::save(&self.dir, snapshot, &temp)?;
        fence.revision = revision;

        Ok(true)
    }

    pub fn clear(&self, epoch: u64) -> Result<(), CoreError> {
        let mut fence = self.fence();

        fence.epoch = epoch;
        fence.revision = 0;

        if !self.enabled() {
            return Ok(());
        }

        cache_snapshot::clear(&self.dir)
    }
}

#[cfg(test)]
#[path = "cache-store-tests.rs"]
mod tests;

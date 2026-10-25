use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const MAX_FILES: usize = 25_000;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 100_000;
pub const MAX_DIRECTORIES: usize = 2048;
pub const SCAN_LIMIT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct WalkCancellation(pub Arc<AtomicBool>);

impl Drop for WalkCancellation {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant, SystemTime};

use crate::server::ServerProcess;

/* what decides a shared server's life */
#[derive(Debug)]
pub struct Usage {
    turns: AtomicUsize,
    hung: AtomicBool,
    idle_since: Mutex<Instant>,
}

/* held while a turn needs the server */
#[derive(Debug)]
pub struct Lease(Arc<Usage>);

/* an upgrade swaps the path or the file */
pub type BinaryStamp = (PathBuf, SystemTime);

pub fn binary_stamp(binary: &Path) -> Option<BinaryStamp> {
    let path = binary.canonicalize().ok()?;
    let modified = path.metadata().and_then(|meta| meta.modified()).ok()?;

    Some((path, modified))
}

impl Default for Usage {
    fn default() -> Self {
        Self {
            turns: AtomicUsize::new(0),
            hung: AtomicBool::new(false),
            idle_since: Mutex::new(Instant::now()),
        }
    }
}

impl Usage {
    pub fn lease(self: &Arc<Self>) -> Lease {
        self.turns.fetch_add(1, Ordering::SeqCst);

        Lease(self.clone())
    }

    pub fn in_use(&self) -> bool {
        self.turns.load(Ordering::SeqCst) > 0
    }

    pub fn hung(&self) -> bool {
        self.hung.load(Ordering::SeqCst)
    }

    /* a turn saw the server stop answering */
    pub fn mark_hung(&self) {
        self.hung.store(true, Ordering::SeqCst);
    }

    fn idle_for(&self) -> Option<Duration> {
        if self.in_use() {
            return None;
        }

        let since = match self.idle_since.lock() {
            Ok(since) => *since,
            Err(poisoned) => *poisoned.into_inner(),
        };

        Some(since.elapsed())
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if self.0.turns.fetch_sub(1, Ordering::SeqCst) != 1 {
            return;
        }

        if let Ok(mut since) = self.0.idle_since.lock() {
            *since = Instant::now();
        }
    }
}

pub type Current = Mutex<Option<ServerProcess>>;

/* dropping the process stops the server */
pub async fn stop_when_idle(slot: Weak<Current>, usage: Arc<Usage>, idle: Duration) {
    loop {
        let waited = usage.idle_for().unwrap_or_default();

        tokio::time::sleep(idle.saturating_sub(waited)).await;

        let Some(slot) = slot.upgrade() else {
            return;
        };
        let Ok(mut current) = slot.lock() else {
            return;
        };
        let ours = current
            .as_ref()
            .is_some_and(|process| Arc::ptr_eq(&process.usage, &usage));

        if !ours {
            return;
        }

        if usage.idle_for().is_some_and(|waited| waited >= idle) {
            tracing::info!(?idle, "stopping the idle opencode server");
            *current = None;

            return;
        }
    }
}

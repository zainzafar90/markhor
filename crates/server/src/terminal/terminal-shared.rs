use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_contract::terminal::{KEPT_OUTPUT_BYTES, TerminalEnd};
use tokio::sync::watch;
use tokio::time::Instant;

use crate::sync::poison_lock::lock;
use crate::terminal::ring::{OutputRing, Read, Snapshot};

/* what viewers read; it outlives the session while a stream drains */
pub struct Shared {
    ring: Mutex<OutputRing>,
    pub head: watch::Sender<u64>,
    pub ended: watch::Sender<Option<TerminalEnd>>,
    viewers: AtomicUsize,
    activity: Mutex<Instant>,
}

/* counts a stream as a viewer until dropped */
pub struct ViewerGuard {
    shared: Arc<Shared>,
}

impl Shared {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            ring: Mutex::new(OutputRing::new(KEPT_OUTPUT_BYTES)),
            head: watch::channel(0).0,
            ended: watch::channel(None).0,
            viewers: AtomicUsize::new(0),
            activity: Mutex::new(Instant::now()),
        })
    }

    pub fn publish(&self, bytes: &[u8]) {
        let mut ring = lock(&self.ring);

        ring.push(bytes);
        self.head.send_replace(ring.end());
    }

    pub fn read(&self, from: u64, max: usize) -> Read {
        lock(&self.ring).read(from, max)
    }

    pub fn snapshot(&self, newest: usize) -> Snapshot {
        lock(&self.ring).snapshot(newest)
    }

    pub fn end(&self) -> u64 {
        lock(&self.ring).end()
    }

    pub fn touch(&self) {
        *lock(&self.activity) = Instant::now();
    }

    pub fn viewers(&self) -> usize {
        self.viewers.load(Ordering::Relaxed)
    }

    /* no viewer and no input for this long */
    pub fn unattended_for(&self) -> Option<Duration> {
        if self.viewers() > 0 {
            return None;
        }

        Some(lock(&self.activity).elapsed())
    }

    pub fn viewer(self: &Arc<Self>) -> ViewerGuard {
        self.viewers.fetch_add(1, Ordering::Relaxed);
        self.touch();

        ViewerGuard {
            shared: self.clone(),
        }
    }

    pub fn finish(&self, end: TerminalEnd) {
        self.ended.send_replace(Some(end));
    }
}

impl Drop for ViewerGuard {
    fn drop(&mut self) {
        self.shared.viewers.fetch_sub(1, Ordering::Relaxed);
        self.shared.touch();
    }
}

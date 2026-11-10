use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_contract::terminal::{KEPT_OUTPUT_BYTES, TerminalEnd};
use tokio::sync::watch;
use tokio::time::Instant;

use crate::secrets::mask_stream::SecretMask;
use crate::sync::poison_lock::lock;
use crate::terminal::ring::{OutputRing, Read, Snapshot};

/* keeps typed echo live; leaks 3 bytes max */
const MIN_HOLD: usize = 4;

/* what viewers read; outlives session while stream drains */
pub struct Shared {
    ring: Mutex<OutputRing>,
    mask: Mutex<SecretMask>,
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
    pub fn new(hidden: &[String]) -> Arc<Self> {
        Arc::new(Self {
            ring: Mutex::new(OutputRing::new(KEPT_OUTPUT_BYTES)),
            mask: Mutex::new(SecretMask::new(&pty_forms(hidden), MIN_HOLD)),
            head: watch::channel(0).0,
            ended: watch::channel(None).0,
            viewers: AtomicUsize::new(0),
            activity: Mutex::new(Instant::now()),
        })
    }

    pub fn publish(&self, bytes: &[u8]) {
        let clean = lock(&self.mask).push(bytes);

        self.append(&clean);
    }

    fn append(&self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }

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
        let rest = lock(&self.mask).finish();

        self.append(&rest);
        self.ended.send_replace(Some(end));
    }
}

/* the PTY prints each LF as CRLF */
fn pty_forms(hidden: &[String]) -> Vec<String> {
    let crlf = hidden
        .iter()
        .filter(|value| value.contains('\n'))
        .map(|value| value.replace('\n', "\r\n"));

    hidden.iter().cloned().chain(crlf).collect()
}

impl Drop for ViewerGuard {
    fn drop(&mut self) {
        self.shared.viewers.fetch_sub(1, Ordering::Relaxed);
        self.shared.touch();
    }
}

#[cfg(test)]
#[path = "terminal-shared-mask-tests.rs"]
mod mask_tests;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use tokio::sync::{Semaphore, watch};

use crate::preview::access::SlotAccess;
use crate::preview::gateway_client::{UpstreamClient, upstream_client};

pub const MAX_BODY: u64 = 32 * 1024 * 1024;

/* the spec's per-slot limits; tests shrink them */
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub connections: usize,
    pub header: Duration,
    pub connect: Duration,
    pub idle: Duration,
    pub body: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            connections: 128,
            header: Duration::from_secs(15),
            connect: Duration::from_secs(5),
            idle: Duration::from_secs(30 * 60),
            body: MAX_BODY,
        }
    }
}

/* what the gateway tasks of one slot share; the table owns the rest */
pub struct SlotShared {
    pub index: u8,
    pub gateway_port: u16,
    pub upstream: SocketAddr,
    pub access: SlotAccess,
    pub limits: Limits,
    pub client: UpstreamClient,
    pub connections: Arc<Semaphore>,
    stopped: AtomicBool,
    began: Instant,
    last_ms: AtomicU64,
    active: AtomicUsize,
    close: watch::Sender<bool>,
}

impl SlotShared {
    pub fn new(index: u8, gateway_port: u16, upstream: SocketAddr, limits: Limits) -> Arc<Self> {
        Arc::new(Self {
            index,
            gateway_port,
            upstream,
            access: SlotAccess::default(),
            limits,
            client: upstream_client(limits.connect),
            connections: Arc::new(Semaphore::new(limits.connections)),
            stopped: AtomicBool::new(false),
            began: Instant::now(),
            last_ms: AtomicU64::new(0),
            active: AtomicUsize::new(0),
            close: watch::channel(false).0,
        })
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }

    /* the dev server went away; only a fresh open serves again */
    pub fn mark_stopped(&self) {
        self.stopped.store(true, Ordering::Release);
    }

    pub fn close_signal(&self) -> watch::Receiver<bool> {
        self.close.subscribe()
    }

    pub fn close(&self) {
        self.close.send_replace(true);
    }

    pub fn touch(&self) {
        let elapsed = u64::try_from(self.began.elapsed().as_millis()).unwrap_or(u64::MAX);

        self.last_ms.store(elapsed, Ordering::Release);
    }

    /* a live request, stream or tunnel keeps the slot awake */
    pub fn begin(self: &Arc<Self>) -> ActiveGuard {
        self.active.fetch_add(1, Ordering::AcqRel);
        self.touch();

        ActiveGuard(self.clone())
    }

    pub fn idle_for(&self) -> Duration {
        if self.active.load(Ordering::Acquire) > 0 {
            return Duration::ZERO;
        }

        let last = Duration::from_millis(self.last_ms.load(Ordering::Acquire));

        self.began.elapsed().saturating_sub(last)
    }
}

pub struct ActiveGuard(Arc<SlotShared>);

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Ordering::AcqRel);
        self.0.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Arc<SlotShared> {
        SlotShared::new(
            0,
            41000,
            "127.0.0.1:5173".parse().unwrap(),
            Limits::default(),
        )
    }

    #[test]
    fn a_slot_counts_as_idle_only_when_nothing_is_in_flight() {
        let slot = shared();
        let guard = slot.begin();

        assert_eq!(slot.idle_for(), Duration::ZERO);

        drop(guard);
        std::thread::sleep(Duration::from_millis(30));

        assert!(slot.idle_for() >= Duration::from_millis(20));
    }

    #[test]
    fn a_request_resets_the_idle_clock() {
        let slot = shared();

        std::thread::sleep(Duration::from_millis(60));
        slot.touch();

        assert!(slot.idle_for() < Duration::from_millis(40));
    }

    #[test]
    fn a_stopped_mark_sticks() {
        let slot = shared();

        assert!(!slot.is_stopped());
        slot.mark_stopped();
        assert!(slot.is_stopped());
    }
}

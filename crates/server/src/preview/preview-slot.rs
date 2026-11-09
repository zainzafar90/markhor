use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use tokio::sync::{Semaphore, watch};

use crate::preview::access::SlotAccess;
use crate::preview::frame_nav::FramePath;
use crate::preview::gateway_client::UpstreamPool;
use crate::preview::listener_check::ListenerCheck;

pub const MAX_BODY: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub connections: usize,
    pub header: Duration,
    pub connect: Duration,
    pub idle: Duration,
    /* an unused upstream connection closes after this */
    pub pool_idle: Duration,
    pub body: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            connections: 128,
            header: Duration::from_secs(15),
            connect: Duration::from_secs(5),
            idle: Duration::from_secs(30 * 60),
            pool_idle: Duration::from_secs(4),
            body: MAX_BODY,
        }
    }
}

pub struct SlotShared {
    pub index: u8,
    pub gateway_port: u16,
    pub upstream: SocketAddr,
    pub access: SlotAccess,
    pub limits: Limits,
    pub client: UpstreamPool,
    pub connections: Arc<Semaphore>,
    pub frame: FramePath,
    stopped: AtomicBool,
    /* nothing is forwarded until the listener is confirmed */
    pub check: ListenerCheck,
    began: Instant,
    last_ms: AtomicU64,
    active: AtomicUsize,
    close: watch::Sender<bool>,
}

impl SlotShared {
    pub fn new(
        index: u8,
        gateway_port: u16,
        upstream: SocketAddr,
        limits: Limits,
        check: ListenerCheck,
    ) -> Arc<Self> {
        Arc::new(Self {
            index,
            gateway_port,
            upstream,
            access: SlotAccess::default(),
            limits,
            client: UpstreamPool::new(limits.connect, limits.pool_idle),
            connections: Arc::new(Semaphore::new(limits.connections)),
            frame: FramePath::default(),
            stopped: AtomicBool::new(false),
            check,
            began: Instant::now(),
            last_ms: AtomicU64::new(0),
            active: AtomicUsize::new(0),
            close: watch::channel(false).0,
        })
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }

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
        self.touch_at(self.began.elapsed());
    }

    fn touch_at(&self, at: Duration) {
        let millis = u64::try_from(at.as_millis()).unwrap_or(u64::MAX);

        self.last_ms.store(millis, Ordering::Release);
    }

    /* busy slots never idle out */
    pub fn begin(self: &Arc<Self>) -> ActiveGuard {
        self.active.fetch_add(1, Ordering::AcqRel);
        self.touch();

        ActiveGuard(self.clone())
    }

    pub fn idle_for(&self) -> Duration {
        self.idle_at(self.began.elapsed())
    }

    fn idle_at(&self, now: Duration) -> Duration {
        if self.active.load(Ordering::Acquire) > 0 {
            return Duration::ZERO;
        }

        let last = Duration::from_millis(self.last_ms.load(Ordering::Acquire));

        now.saturating_sub(last)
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
    use crate::preview::listener_check::system_reader;

    fn shared() -> Arc<SlotShared> {
        SlotShared::new(
            0,
            41000,
            "127.0.0.1:5173".parse().unwrap(),
            Limits::default(),
            ListenerCheck::new(0, String::new(), system_reader),
        )
    }

    #[test]
    fn a_slot_counts_as_idle_only_when_nothing_is_in_flight() {
        let slot = shared();
        let guard = slot.begin();

        assert_eq!(slot.idle_for(), Duration::ZERO);

        drop(guard);
        slot.touch_at(Duration::from_secs(1));

        assert_eq!(slot.idle_at(Duration::from_secs(4)), Duration::from_secs(3));
    }

    #[test]
    fn a_request_resets_the_idle_clock() {
        let slot = shared();

        slot.touch_at(Duration::from_secs(1));
        assert_eq!(slot.idle_at(Duration::from_secs(4)), Duration::from_secs(3));

        slot.touch_at(Duration::from_secs(4));
        assert_eq!(slot.idle_at(Duration::from_secs(4)), Duration::ZERO);
    }

    #[test]
    fn a_stopped_mark_sticks() {
        let slot = shared();

        assert!(!slot.is_stopped());
        slot.mark_stopped();
        assert!(slot.is_stopped());
    }
}

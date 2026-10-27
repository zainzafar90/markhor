use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

use crate::preview::scan_parse::SocketRow;
use crate::preview::sweep_ports::{holds, listening_of};

/* longest a replaced listener goes unnoticed */
pub const VERIFIED_FOR: Duration = Duration::from_secs(10);

pub type Rows = Pin<Box<dyn Future<Output = Option<Vec<SocketRow>>> + Send>>;

pub type Reader = fn(Vec<u32>) -> Rows;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Holds,
    Lost,
    Unreadable,
}

pub fn system_reader(pids: Vec<u32>) -> Rows {
    Box::pin(async move { listening_of(&pids).await })
}

/* one read serves the whole window */
pub struct ListenerCheck {
    pid: u32,
    read: Reader,
    began: Instant,
    /* millis since began, plus one; zero means never verified */
    verified_ms: AtomicU64,
    gate: Mutex<()>,
}

impl ListenerCheck {
    pub fn new(pid: u32, read: Reader) -> Self {
        Self {
            pid,
            read,
            began: Instant::now(),
            verified_ms: AtomicU64::new(0),
            gate: Mutex::new(()),
        }
    }

    pub async fn verify(&self, upstream: SocketAddr) -> Verdict {
        if self.fresh() {
            return Verdict::Holds;
        }

        let _one_read = self.gate.lock().await;

        if self.fresh() {
            return Verdict::Holds;
        }

        match (self.read)(vec![self.pid]).await {
            Some(rows) if holds(&rows, self.pid, upstream) => {
                self.verified_ms.store(self.now_ms() + 1, Ordering::Release);

                Verdict::Holds
            }
            Some(_) => Verdict::Lost,
            None => Verdict::Unreadable,
        }
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(self.began.elapsed().as_millis()).unwrap_or(u64::MAX - 1)
    }

    fn fresh(&self) -> bool {
        let window = u64::try_from(VERIFIED_FOR.as_millis()).unwrap_or(u64::MAX);

        match self.verified_ms.load(Ordering::Acquire) {
            0 => false,
            at => self.now_ms().saturating_sub(at - 1) < window,
        }
    }
}

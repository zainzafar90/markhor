use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use tokio::time::Instant;

use crate::sync::poison_lock::lock;

pub const MUTATIONS_PER_MINUTE: f64 = 120.0;
pub const PAIRING_LINKS_PER_10_MINUTES: f64 = 5.0;
pub const CHUNK_PUTS_PER_MINUTE: f64 = 600.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Allowed,
    Limited { retry_after_secs: u64 },
}

/* tokens refill continuously up to capacity */
#[derive(Debug, Clone, Copy)]
pub struct Bucket {
    pub(in crate::access) capacity: f64,
    per_second: f64,
    pub(in crate::access) tokens: f64,
    updated: Instant,
}

impl Bucket {
    pub fn new(capacity: f64, per_second: f64, now: Instant) -> Self {
        Self {
            capacity,
            per_second,
            tokens: capacity,
            updated: now,
        }
    }

    pub fn refill(&mut self, now: Instant) {
        let elapsed = now.saturating_duration_since(self.updated).as_secs_f64();

        self.tokens = (self.tokens + elapsed * self.per_second).min(self.capacity);
        self.updated = now;
    }

    /* None: enough tokens now */
    pub fn shortfall(&self, amount: f64) -> Option<Duration> {
        if self.tokens >= amount {
            return None;
        }

        Some(Duration::from_secs_f64(
            (amount - self.tokens) / self.per_second,
        ))
    }

    pub fn spend(&mut self, amount: f64) {
        self.tokens -= amount;
    }

    /* Err: how long until `amount` is available */
    pub fn take(&mut self, now: Instant, amount: f64) -> Result<(), Duration> {
        self.refill(now);

        match self.shortfall(amount) {
            Some(retry_after) => Err(retry_after),
            None => {
                self.spend(amount);

                Ok(())
            }
        }
    }
}

pub(in crate::access) fn mutations(now: Instant) -> Bucket {
    Bucket::new(MUTATIONS_PER_MINUTE, MUTATIONS_PER_MINUTE / 60.0, now)
}

fn chunk_puts(now: Instant) -> Bucket {
    Bucket::new(CHUNK_PUTS_PER_MINUTE, CHUNK_PUTS_PER_MINUTE / 60.0, now)
}

fn pairing_links(now: Instant) -> Bucket {
    Bucket::new(
        PAIRING_LINKS_PER_10_MINUTES,
        PAIRING_LINKS_PER_10_MINUTES / 600.0,
        now,
    )
}

pub(in crate::access) fn admission(bucket: &mut Bucket, now: Instant) -> Admission {
    match bucket.take(now, 1.0) {
        Ok(()) => Admission::Allowed,
        Err(retry_after) => Admission::Limited {
            retry_after_secs: retry_after.as_secs().max(1),
        },
    }
}

/* one token exists, so one bucket */
pub struct RateLimiter {
    bucket: Mutex<Bucket>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            bucket: Mutex::new(mutations(Instant::now())),
        }
    }

    /* links are credentials, so far fewer than mutations */
    pub fn for_pairing_links() -> Self {
        Self {
            bucket: Mutex::new(pairing_links(Instant::now())),
        }
    }

    /* spent before auth, so roomy */
    pub fn for_chunk_puts() -> Self {
        Self {
            bucket: Mutex::new(chunk_puts(Instant::now())),
        }
    }

    pub fn per_minute(count: f64) -> Self {
        Self {
            bucket: Mutex::new(Bucket::new(count, count / 60.0, Instant::now())),
        }
    }

    pub fn check(&self) -> Admission {
        admission(&mut self.lock(), Instant::now())
    }

    fn lock(&self) -> MutexGuard<'_, Bucket> {
        lock(&self.bucket)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_of_120_then_limited_then_refills() {
        let start = Instant::now();
        let mut bucket = mutations(start);

        for _ in 0..120 {
            assert_eq!(admission(&mut bucket, start), Admission::Allowed);
        }

        assert_eq!(
            admission(&mut bucket, start),
            Admission::Limited {
                retry_after_secs: 1
            }
        );
        assert_eq!(
            admission(&mut bucket, start + Duration::from_millis(600)),
            Admission::Allowed
        );
    }

    #[test]
    fn pairing_links_allow_a_burst_of_5_then_one_per_two_minutes() {
        let start = Instant::now();
        let mut bucket = pairing_links(start);

        for _ in 0..5 {
            assert_eq!(admission(&mut bucket, start), Admission::Allowed);
        }

        assert_eq!(
            admission(&mut bucket, start),
            Admission::Limited {
                retry_after_secs: 120
            }
        );
        assert_eq!(
            admission(&mut bucket, start + Duration::from_secs(121)),
            Admission::Allowed
        );
    }

    #[test]
    fn a_shortfall_is_the_exact_time_to_the_missing_tokens() {
        let start = Instant::now();
        let mut bucket = Bucket::new(4.0, 2.0, start);

        assert_eq!(bucket.take(start, 4.0), Ok(()));
        assert_eq!(bucket.take(start, 1.0), Err(Duration::from_millis(500)));
        assert_eq!(bucket.take(start, 3.0), Err(Duration::from_millis(1500)));
    }
}

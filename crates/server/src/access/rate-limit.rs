use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use tokio::time::Instant;

pub const MUTATIONS_PER_MINUTE: f64 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Allowed,
    Limited { retry_after_secs: u64 },
}

#[derive(Debug, Clone, Copy)]
pub struct Bucket {
    tokens: f64,
    updated: Instant,
}

impl Bucket {
    pub fn full(now: Instant) -> Self {
        Self {
            tokens: MUTATIONS_PER_MINUTE,
            updated: now,
        }
    }

    /* token bucket: 120 burst, refills 2 per second */
    pub fn admit(&mut self, now: Instant) -> Admission {
        let per_second = MUTATIONS_PER_MINUTE / 60.0;
        let elapsed = now.saturating_duration_since(self.updated).as_secs_f64();

        self.tokens = (self.tokens + elapsed * per_second).min(MUTATIONS_PER_MINUTE);
        self.updated = now;

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;

            return Admission::Allowed;
        }

        let wait = Duration::from_secs_f64((1.0 - self.tokens) / per_second);

        Admission::Limited {
            retry_after_secs: wait.as_secs().max(1),
        }
    }
}

/* one token exists, so one bucket */
pub struct RateLimiter {
    bucket: Mutex<Bucket>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            bucket: Mutex::new(Bucket::full(Instant::now())),
        }
    }

    pub fn check(&self) -> Admission {
        self.lock().admit(Instant::now())
    }

    fn lock(&self) -> MutexGuard<'_, Bucket> {
        match self.bucket.lock() {
            Ok(bucket) => bucket,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_of_120_then_limited_then_refills() {
        let start = Instant::now();
        let mut bucket = Bucket::full(start);

        for _ in 0..120 {
            assert_eq!(bucket.admit(start), Admission::Allowed);
        }

        assert_eq!(
            bucket.admit(start),
            Admission::Limited {
                retry_after_secs: 1
            }
        );
        assert_eq!(
            bucket.admit(start + Duration::from_millis(600)),
            Admission::Allowed
        );
    }
}

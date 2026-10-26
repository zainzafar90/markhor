use tokio::time::Instant;

use crate::access::rate_limit::Bucket;

pub const WRITES_PER_SECOND: u32 = 200;
pub const BYTES_PER_SECOND: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Allowed,
    Limited { retry_after_ms: u64 },
}

/* one terminal's input: writes and bytes per second */
pub struct InputLimit {
    writes: Bucket,
    bytes: Bucket,
}

impl InputLimit {
    pub fn new(now: Instant) -> Self {
        Self {
            writes: Bucket::new(
                f64::from(WRITES_PER_SECOND),
                f64::from(WRITES_PER_SECOND),
                now,
            ),
            bytes: Bucket::new(BYTES_PER_SECOND as f64, BYTES_PER_SECOND as f64, now),
        }
    }

    pub fn admit(&mut self, now: Instant, bytes: usize) -> Admission {
        let need = bytes as f64;

        self.writes.refill(now);
        self.bytes.refill(now);

        let wait = self.writes.shortfall(1.0).max(self.bytes.shortfall(need));

        match wait {
            None => {
                self.writes.spend(1.0);
                self.bytes.spend(need);

                Admission::Allowed
            }
            Some(wait) => Admission::Limited {
                retry_after_ms: u64::try_from(wait.as_nanos().div_ceil(1_000_000))
                    .unwrap_or(u64::MAX)
                    .max(1),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn two_hundred_writes_pass_in_a_second_and_the_next_waits() {
        let start = Instant::now();
        let mut limit = InputLimit::new(start);

        for _ in 0..WRITES_PER_SECOND {
            assert_eq!(limit.admit(start, 1), Admission::Allowed);
        }

        assert!(matches!(limit.admit(start, 1), Admission::Limited { .. }));
    }

    #[test]
    fn the_wait_is_the_slower_of_the_two_buckets_in_whole_milliseconds() {
        let start = Instant::now();
        let mut limit = InputLimit::new(start);

        for _ in 0..WRITES_PER_SECOND {
            limit.admit(start, 1);
        }

        assert_eq!(
            limit.admit(start, 1),
            Admission::Limited { retry_after_ms: 5 }
        );

        limit.admit(start + Duration::from_secs(1), BYTES_PER_SECOND);

        assert_eq!(
            limit.admit(start + Duration::from_secs(1), 1),
            Admission::Limited { retry_after_ms: 1 }
        );
    }

    #[test]
    fn a_megabyte_passes_in_a_second_and_more_waits() {
        let start = Instant::now();
        let mut limit = InputLimit::new(start);

        assert_eq!(limit.admit(start, BYTES_PER_SECOND), Admission::Allowed);
        assert!(matches!(limit.admit(start, 1), Admission::Limited { .. }));
    }

    #[test]
    fn the_limit_refills_with_time() {
        let start = Instant::now();
        let mut limit = InputLimit::new(start);

        limit.admit(start, BYTES_PER_SECOND);

        assert_eq!(
            limit.admit(start + Duration::from_secs(1), 10),
            Admission::Allowed
        );
    }

    #[test]
    fn a_refused_write_spends_nothing() {
        let start = Instant::now();
        let mut limit = InputLimit::new(start);

        limit.admit(start, BYTES_PER_SECOND);
        limit.admit(start, 1);

        assert_eq!(
            limit.admit(start + Duration::from_secs(1), BYTES_PER_SECOND),
            Admission::Allowed
        );
    }
}

use tokio::time::Instant;

pub const WRITES_PER_SECOND: u32 = 200;
pub const BYTES_PER_SECOND: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Allowed,
    Limited { retry_after_ms: u64 },
}

/* one terminal's input: writes and bytes per second */
pub struct InputLimit {
    writes: f64,
    bytes: f64,
    updated: Instant,
}

impl InputLimit {
    pub fn new(now: Instant) -> Self {
        Self {
            writes: f64::from(WRITES_PER_SECOND),
            bytes: BYTES_PER_SECOND as f64,
            updated: now,
        }
    }

    pub fn admit(&mut self, now: Instant, bytes: usize) -> Admission {
        let elapsed = now.saturating_duration_since(self.updated).as_secs_f64();
        let writes_cap = f64::from(WRITES_PER_SECOND);
        let bytes_cap = BYTES_PER_SECOND as f64;

        self.writes = (self.writes + elapsed * writes_cap).min(writes_cap);
        self.bytes = (self.bytes + elapsed * bytes_cap).min(bytes_cap);
        self.updated = now;

        let need = bytes as f64;

        if self.writes >= 1.0 && self.bytes >= need {
            self.writes -= 1.0;
            self.bytes -= need;

            return Admission::Allowed;
        }

        let by_writes = (1.0 - self.writes).max(0.0) / writes_cap;
        let by_bytes = (need - self.bytes).max(0.0) / bytes_cap;
        let wait = by_writes.max(by_bytes);

        Admission::Limited {
            retry_after_ms: (wait * 1000.0).ceil().max(1.0) as u64,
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

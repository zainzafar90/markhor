use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use tokio::sync::Notify;

pub const MAX_QUEUED_LINES: usize = 256;
pub const MAX_QUEUED_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_HELD_REQUESTS: usize = 64;
pub const MAX_HELD_BYTES: usize = 1024 * 1024;

/* a refusal, never a drop of an accepted line */
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InputOverload {
    #[error("The agent has too many messages waiting ({limit}).")]
    Lines { limit: usize },
    #[error("The agent has too much waiting to be read ({limit} bytes).")]
    Bytes { limit: usize },
}

fn check(
    (lines, bytes): (usize, usize),
    add: usize,
    (max_lines, max_bytes): (usize, usize),
) -> Result<(), InputOverload> {
    if lines >= max_lines {
        return Err(InputOverload::Lines { limit: max_lines });
    }

    if bytes.saturating_add(add) > max_bytes {
        return Err(InputOverload::Bytes { limit: max_bytes });
    }

    Ok(())
}

/* held requests of a parked agent: count and bytes */
pub fn check_held(held: &[String], line: &str) -> Result<(), InputOverload> {
    let bytes = held.iter().map(String::len).sum();

    check(
        (held.len(), bytes),
        line.len(),
        (MAX_HELD_REQUESTS, MAX_HELD_BYTES),
    )
}

/* lines written to an agent but not yet flushed */
#[derive(Debug, Default)]
pub struct QueueLoad {
    lines: AtomicUsize,
    bytes: AtomicUsize,
    closed: AtomicBool,
    freed: Notify,
}

impl QueueLoad {
    pub fn check(&self, add: usize) -> Result<(), InputOverload> {
        let load = (
            self.lines.load(Ordering::Acquire),
            self.bytes.load(Ordering::Acquire),
        );

        check(load, add, (MAX_QUEUED_LINES, MAX_QUEUED_BYTES))
    }

    pub fn queued(&self, len: usize) {
        self.lines.fetch_add(1, Ordering::AcqRel);
        self.bytes.fetch_add(len, Ordering::AcqRel);
    }

    pub fn flushed(&self, len: usize) {
        self.lines.fetch_sub(1, Ordering::AcqRel);
        self.bytes.fetch_sub(len, Ordering::AcqRel);
        self.freed.notify_waiters();
    }

    /* the writer is gone; nothing will flush */
    pub fn close(&self) {
        self.closed.store(true, Ordering::Release);
        self.freed.notify_waiters();
    }

    /* backpressure for a reply that must not be dropped */
    pub async fn room(&self, add: usize) {
        loop {
            let freed = self.freed.notified();

            tokio::pin!(freed);
            freed.as_mut().enable();

            if self.closed.load(Ordering::Acquire) || self.check(add).is_ok() {
                return;
            }

            freed.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_queue_refuses_by_count_then_by_bytes() {
        let load = QueueLoad::default();

        assert_eq!(load.check(10), Ok(()));
        assert_eq!(
            load.check(MAX_QUEUED_BYTES + 1),
            Err(InputOverload::Bytes {
                limit: MAX_QUEUED_BYTES
            })
        );

        for _ in 0..MAX_QUEUED_LINES {
            load.queued(1);
        }

        assert_eq!(
            load.check(1),
            Err(InputOverload::Lines {
                limit: MAX_QUEUED_LINES
            })
        );

        load.flushed(1);

        assert_eq!(load.check(1), Ok(()));
    }

    #[tokio::test]
    async fn room_waits_for_a_flush_and_never_waits_on_a_closed_queue() {
        let load = std::sync::Arc::new(QueueLoad::default());

        for _ in 0..MAX_QUEUED_LINES {
            load.queued(1);
        }

        let waiting = tokio::spawn({
            let load = load.clone();

            async move { load.room(1).await }
        });

        tokio::task::yield_now().await;

        assert!(!waiting.is_finished());

        load.flushed(1);
        waiting.await.expect("room returns after a flush");

        load.queued(1);
        load.close();
        load.room(1).await;
    }

    #[test]
    fn held_requests_refuse_past_either_limit() {
        let few = vec!["{}".to_owned(); MAX_HELD_REQUESTS - 1];
        let full = vec!["{}".to_owned(); MAX_HELD_REQUESTS];
        let big = vec!["x".repeat(MAX_HELD_BYTES)];

        assert_eq!(check_held(&few, "{}"), Ok(()));
        assert!(matches!(
            check_held(&full, "{}"),
            Err(InputOverload::Lines { .. })
        ));
        assert!(matches!(
            check_held(&big, "{}"),
            Err(InputOverload::Bytes { .. })
        ));
    }
}

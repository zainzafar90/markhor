use std::sync::atomic::{AtomicU64, Ordering};

/* only the newest switch attempt may finish */
#[derive(Default)]
pub struct Fence(AtomicU64);

impl Fence {
    pub fn begin(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn is_current(&self, ticket: u64) -> bool {
        self.0.load(Ordering::SeqCst) == ticket
    }

    pub fn if_current(&self, ticket: u64, act: impl FnOnce()) -> bool {
        let current = self.is_current(ticket);

        if current {
            act();
        }
        current
    }

    pub fn check(&self, ticket: u64) -> Result<(), String> {
        if self.is_current(ticket) {
            Ok(())
        } else {
            Err("A newer server choice replaced this one.".to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_ticket_passes() {
        let fence = Fence::default();
        let slow = fence.begin();
        let newest = fence.begin();

        assert!(fence.check(slow).is_err());
        assert_eq!(fence.check(newest), Ok(()));
    }

    #[test]
    fn a_stale_connection_runs_nothing() {
        let fence = Fence::default();
        let stale = fence.begin();
        let newest = fence.begin();
        let mut ran = Vec::new();

        assert!(!fence.if_current(stale, || ran.push("stale")));
        assert!(fence.if_current(newest, || ran.push("newest")));
        assert_eq!(ran, ["newest"]);
    }
}

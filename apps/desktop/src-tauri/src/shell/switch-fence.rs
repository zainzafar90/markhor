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
}

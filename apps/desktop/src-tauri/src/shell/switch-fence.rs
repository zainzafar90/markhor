use std::sync::{Mutex, MutexGuard};

/* only the newest switch attempt may finish */
#[derive(Default)]
pub struct Fence(Mutex<u64>);

impl Fence {
    fn latest(&self) -> MutexGuard<'_, u64> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn begin(&self) -> u64 {
        let mut latest = self.latest();

        *latest += 1;
        *latest
    }

    pub fn is_current(&self, ticket: u64) -> bool {
        *self.latest() == ticket
    }

    /* act holds the fence: sync, short, never re-enters it */
    pub fn with_current<T>(&self, ticket: u64, act: impl FnOnce() -> T) -> Result<T, String> {
        let latest = self.latest();

        if *latest == ticket {
            Ok(act())
        } else {
            Err("A newer server choice replaced this one.".to_owned())
        }
    }

    pub fn if_current(&self, ticket: u64, act: impl FnOnce()) -> bool {
        self.with_current(ticket, act).is_ok()
    }

    pub fn check(&self, ticket: u64) -> Result<(), String> {
        self.with_current(ticket, || ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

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

    #[test]
    fn a_newer_choice_cannot_begin_while_an_older_act_runs() {
        let fence = Fence::default();
        let older = fence.begin();
        let began = AtomicBool::new(false);

        std::thread::scope(|scope| {
            let ran = fence.if_current(older, || {
                scope.spawn(|| {
                    fence.begin();
                    began.store(true, Ordering::SeqCst);
                });
                std::thread::sleep(Duration::from_millis(100));
                assert!(!began.load(Ordering::SeqCst));
            });

            assert!(ran);
        });
        assert!(began.load(Ordering::SeqCst));
        assert!(fence.check(older).is_err());
    }
}

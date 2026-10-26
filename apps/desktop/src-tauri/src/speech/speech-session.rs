use std::sync::Mutex;

use tauri::async_runtime::JoinHandle;

use crate::speech::event::{Failure, Reason};

/* one mic, so one take at a time */
#[derive(Default)]
pub struct Speech {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    next: u64,
    active: Option<u64>,
    backstop: Option<JoinHandle<()>>,
}

impl Speech {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /* the id that marks this take's events */
    pub fn begin(&self) -> Result<u64, Failure> {
        let mut inner = self.lock();

        if inner.active.is_some() {
            return Err(Failure::new(Reason::Busy, "Dictation is already listening"));
        }

        inner.next += 1;
        inner.active = Some(inner.next);
        Ok(inner.next)
    }

    /* late events from an ended take are dropped */
    pub fn is_current(&self, id: u64) -> bool {
        self.lock().active == Some(id)
    }

    pub fn current(&self) -> Option<u64> {
        self.lock().active
    }

    /* a take that already ended needs no backstop */
    pub fn hold_backstop(&self, id: u64, backstop: JoinHandle<()>) {
        let mut inner = self.lock();

        if inner.active == Some(id) {
            inner.backstop = Some(backstop);
        } else {
            backstop.abort();
        }
    }

    /* true only for the call that ended it */
    pub fn finish(&self, id: u64) -> bool {
        let mut inner = self.lock();

        if inner.active == Some(id) {
            inner.active = None;

            if let Some(backstop) = inner.backstop.take() {
                backstop.abort();
            }

            return true;
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_second_take_is_busy_until_the_first_ends() {
        let speech = Speech::default();
        let first = speech.begin().unwrap_or_default();
        let second = speech.begin();

        assert_eq!(second.map_err(|failure| failure.reason), Err(Reason::Busy));
        assert!(speech.finish(first));
        assert!(speech.begin().is_ok());
    }

    #[test]
    fn events_from_an_older_take_are_not_current() {
        let speech = Speech::default();
        let first = speech.begin().unwrap_or_default();

        speech.finish(first);

        let second = speech.begin().unwrap_or_default();

        assert!(!speech.is_current(first));
        assert!(speech.is_current(second));
        assert_eq!(speech.current(), Some(second));
    }

    struct Dropped(Arc<AtomicBool>);

    impl Drop for Dropped {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    fn waiting_task(flag: &Arc<AtomicBool>) -> JoinHandle<()> {
        let guard = Dropped(Arc::clone(flag));

        tauri::async_runtime::spawn(async move {
            let _held = guard;

            tokio::time::sleep(Duration::from_secs(60)).await;
        })
    }

    fn dropped_within_two_seconds(flag: &AtomicBool) -> bool {
        for _ in 0..200 {
            if flag.load(Ordering::SeqCst) {
                return true;
            }

            std::thread::sleep(Duration::from_millis(10));
        }

        false
    }

    #[test]
    fn finishing_a_take_stops_its_backstop() {
        let speech = Speech::default();
        let id = speech.begin().unwrap_or_default();
        let dropped = Arc::new(AtomicBool::new(false));

        speech.hold_backstop(id, waiting_task(&dropped));
        assert!(speech.finish(id));
        assert!(dropped_within_two_seconds(&dropped));
    }

    #[test]
    fn a_backstop_for_an_ended_take_is_stopped_at_once() {
        let speech = Speech::default();
        let id = speech.begin().unwrap_or_default();
        let dropped = Arc::new(AtomicBool::new(false));

        speech.finish(id);
        speech.hold_backstop(id, waiting_task(&dropped));
        assert!(dropped_within_two_seconds(&dropped));
    }

    #[test]
    fn only_the_first_finish_of_a_take_counts() {
        let speech = Speech::default();
        let id = speech.begin().unwrap_or_default();

        assert!(speech.finish(id));
        assert!(!speech.finish(id));
        assert_eq!(speech.current(), None);
    }
}

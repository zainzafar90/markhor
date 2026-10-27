use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::*;

const OWNER: &str = "main-1";

#[test]
fn a_second_take_is_busy_until_the_first_ends() {
    let speech = Speech::default();
    let first = speech.begin(OWNER).unwrap_or_default();
    let second = speech.begin(OWNER);

    assert_eq!(second.map_err(|failure| failure.reason), Err(Reason::Busy));
    assert!(speech.finish(first));
    assert!(speech.begin(OWNER).is_ok());
}

#[test]
fn events_from_an_older_take_are_not_current() {
    let speech = Speech::default();
    let first = speech.begin(OWNER).unwrap_or_default();

    speech.finish(first);

    let second = speech.begin(OWNER).unwrap_or_default();

    assert!(!speech.is_current(first));
    assert!(speech.is_current(second));
    assert_eq!(speech.current_for(OWNER), Some(second));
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
    let id = speech.begin(OWNER).unwrap_or_default();
    let dropped = Arc::new(AtomicBool::new(false));

    speech.hold_backstop(id, waiting_task(&dropped));
    assert!(speech.finish(id));
    assert!(dropped_within_two_seconds(&dropped));
}

#[test]
fn a_backstop_for_an_ended_take_is_stopped_at_once() {
    let speech = Speech::default();
    let id = speech.begin(OWNER).unwrap_or_default();
    let dropped = Arc::new(AtomicBool::new(false));

    speech.finish(id);
    speech.hold_backstop(id, waiting_task(&dropped));
    assert!(dropped_within_two_seconds(&dropped));
}

#[test]
fn only_the_first_finish_of_a_take_counts() {
    let speech = Speech::default();
    let id = speech.begin(OWNER).unwrap_or_default();

    assert!(speech.finish(id));
    assert!(!speech.finish(id));
    assert_eq!(speech.current_for(OWNER), None);
}

#[test]
fn a_window_cannot_reach_another_windows_take() {
    let speech = Speech::default();
    let id = speech.begin(OWNER).unwrap_or_default();

    assert_eq!(speech.current_for("main-2"), None);
    assert_eq!(speech.end_for("main-2"), None);
    assert!(speech.is_current(id));
}

#[test]
fn a_closed_page_ends_its_take_and_drops_its_late_events() {
    let speech = Speech::default();
    let id = speech.begin(OWNER).unwrap_or_default();

    assert_eq!(speech.end_for(OWNER), Some(id));
    assert!(!speech.is_current(id));
    assert_eq!(speech.end_for(OWNER), None);
    assert!(speech.begin(OWNER).is_ok());
}

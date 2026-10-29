use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;

#[derive(Default)]
struct Seen {
    calls: Mutex<Vec<ChatChangeSet>>,
}

impl ChatListener for Seen {
    fn on_chat_change(&self, changes: ChatChangeSet) {
        self.calls.lock().unwrap().push(changes);
    }
}

fn calls(seen: &Seen) -> Vec<ChatChangeSet> {
    seen.calls.lock().unwrap().clone()
}

#[tokio::test]
async fn a_burst_is_one_call_per_window_with_every_flag_merged() {
    let notifier = ChatNotifier::new(Handle::current());
    let seen = Arc::new(Seen::default());
    let _sub = notifier.subscribe(seen.clone()).unwrap();

    tokio::time::sleep(Duration::from_millis(50)).await;
    seen.calls.lock().unwrap().clear();

    for _ in 0..100 {
        notifier.notify(ChatChange::Rows);
    }

    notifier.notify(ChatChange::Header);
    tokio::time::sleep(Duration::from_millis(80)).await;

    let got = calls(&seen);

    assert_eq!(got.len(), 1);
    assert!(got[0].rows && got[0].header && !got[0].settings);
}

#[tokio::test]
async fn cancel_stops_delivery_and_a_slow_listener_never_queues_more_than_one_set() {
    struct Slow(Mutex<u32>);

    impl ChatListener for Slow {
        fn on_chat_change(&self, _changes: ChatChangeSet) {
            *self.0.lock().unwrap() += 1;
            std::thread::sleep(Duration::from_millis(60));
        }
    }

    let notifier = ChatNotifier::new(Handle::current());
    let slow = Arc::new(Slow(Mutex::new(0)));
    let sub = notifier.subscribe(slow.clone()).unwrap();

    for _ in 0..20 {
        notifier.notify(ChatChange::Rows);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let during = *slow.0.lock().unwrap();

    assert!(during <= 8, "{during}");
    sub.cancel();
    tokio::time::sleep(Duration::from_millis(150)).await;

    let after = *slow.0.lock().unwrap();

    notifier.notify(ChatChange::Rows);
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(*slow.0.lock().unwrap(), after);
}

#[tokio::test]
async fn dropping_the_notifier_ends_every_worker() {
    let notifier = ChatNotifier::new(Handle::current());
    let seen = Arc::new(Seen::default());
    let _sub = notifier.subscribe(seen.clone()).unwrap();

    tokio::time::sleep(Duration::from_millis(40)).await;
    drop(notifier);
    tokio::time::sleep(Duration::from_millis(40)).await;

    assert_eq!(Arc::strong_count(&seen), 1);
}

#[tokio::test]
async fn dropping_the_subscription_cancels_it() {
    let notifier = ChatNotifier::new(Handle::current());
    let seen = Arc::new(Seen::default());
    let sub = notifier.subscribe(seen.clone()).unwrap();

    tokio::time::sleep(Duration::from_millis(40)).await;
    drop(sub);
    seen.calls.lock().unwrap().clear();
    notifier.notify(ChatChange::Rows);
    tokio::time::sleep(Duration::from_millis(80)).await;

    assert!(calls(&seen).is_empty());
}

#[tokio::test]
async fn calls_are_spaced_from_the_last_return_not_from_the_timer() {
    struct Stamps(Mutex<Vec<std::time::Instant>>);

    impl ChatListener for Stamps {
        fn on_chat_change(&self, _changes: ChatChangeSet) {
            self.0.lock().unwrap().push(std::time::Instant::now());
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    let notifier = ChatNotifier::new(Handle::current());
    let stamps = Arc::new(Stamps(Mutex::new(Vec::new())));
    let _sub = notifier.subscribe(stamps.clone()).unwrap();

    for _ in 0..12 {
        notifier.notify(ChatChange::Rows);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    tokio::time::sleep(Duration::from_millis(150)).await;

    let seen = stamps.0.lock().unwrap().clone();

    for pair in seen.windows(2) {
        assert!(pair[1].duration_since(pair[0]) >= Duration::from_millis(40 + 15));
    }
}

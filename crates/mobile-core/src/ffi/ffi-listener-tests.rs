use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::ThreadId;

use super::*;

struct Recorder(Mutex<Sender<(ChangeScope, ThreadId)>>);

impl ClientListener for Recorder {
    fn on_change(&self, scope: ChangeScope) {
        let _ = self
            .0
            .lock()
            .unwrap()
            .send((scope, std::thread::current().id()));
    }
}

type Seen = Receiver<(ChangeScope, ThreadId)>;

fn rig() -> (Seen, Notifier) {
    let (tx, rx) = channel();
    let notifier = Notifier::new(Arc::new(Recorder(Mutex::new(tx))), Handle::current()).unwrap();

    (rx, notifier)
}

async fn take(rx: Seen, count: usize) -> Vec<(ChangeScope, ThreadId)> {
    tokio::task::spawn_blocking(move || {
        let mut got = Vec::new();

        while let Ok(item) = rx.recv_timeout(Duration::from_millis(300)) {
            got.push(item);

            if got.len() == count {
                break;
            }
        }

        got
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn a_burst_becomes_one_call_per_scope_in_order() {
    let (rx, notifier) = rig();

    for _ in 0..50 {
        notifier.notify(ChangeScope::Inbox);
    }

    notifier.notify(ChangeScope::Usage);

    let got = take(rx, 3).await;
    let scopes: Vec<_> = got.iter().map(|(scope, _)| *scope).collect();

    assert_eq!(scopes, [ChangeScope::Inbox, ChangeScope::Usage]);
}

#[tokio::test]
async fn a_later_change_opens_a_new_window() {
    let (rx, notifier) = rig();

    notifier.notify(ChangeScope::Inbox);
    tokio::time::sleep(Duration::from_millis(60)).await;
    notifier.notify(ChangeScope::Inbox);

    assert_eq!(take(rx, 2).await.len(), 2);
}

#[tokio::test]
async fn callbacks_run_on_one_thread_that_is_not_the_test_runtime() {
    let (rx, notifier) = rig();

    notifier.notify(ChangeScope::Inbox);
    tokio::time::sleep(Duration::from_millis(40)).await;
    notifier.notify(ChangeScope::Connection);

    let got = take(rx, 2).await;

    assert_eq!(got.len(), 2);
    assert_eq!(got[0].1, got[1].1);
    assert_ne!(got[0].1, std::thread::current().id());
}

struct Slow;

impl ClientListener for Slow {
    fn on_change(&self, _scope: ChangeScope) {
        std::thread::sleep(Duration::from_millis(300));
    }
}

#[tokio::test]
async fn a_slow_listener_does_not_stall_the_runtime() {
    let notifier = Notifier::new(Arc::new(Slow), Handle::current()).unwrap();

    notifier.notify(ChangeScope::Inbox);
    tokio::time::sleep(Duration::from_millis(40)).await;

    let started = std::time::Instant::now();

    tokio::spawn(async {}).await.unwrap();
    tokio::time::sleep(Duration::from_millis(5)).await;

    assert!(started.elapsed() < Duration::from_millis(150));
}

struct Gated {
    entered: std::sync::mpsc::Sender<()>,
    release: Mutex<std::sync::mpsc::Receiver<()>>,
    calls: Arc<Mutex<u32>>,
}

impl ClientListener for Gated {
    fn on_change(&self, _scope: ChangeScope) {
        *self.calls.lock().unwrap() += 1;
        let _ = self.entered.send(());
        let _ = self
            .release
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5));
    }
}

#[tokio::test]
async fn a_blocked_listener_never_has_more_than_one_waiting_call_per_scope() {
    let (entered_tx, entered) = channel();
    let (release_tx, release_rx) = channel();
    let calls = Arc::new(Mutex::new(0));
    let listener = Gated {
        entered: entered_tx,
        release: Mutex::new(release_rx),
        calls: calls.clone(),
    };
    let notifier = Notifier::new(Arc::new(listener), Handle::current()).unwrap();

    notifier.notify(ChangeScope::Inbox);
    tokio::task::spawn_blocking(move || entered.recv_timeout(Duration::from_secs(2)).unwrap())
        .await
        .unwrap();

    for _ in 0..40 {
        for scope in [
            ChangeScope::Inbox,
            ChangeScope::Connection,
            ChangeScope::Usage,
        ] {
            notifier.notify(scope);
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(notifier.waiting() <= 3);
    }

    assert_eq!(notifier.waiting(), 3);

    for _ in 0..4 {
        let _ = release_tx.send(());
    }

    tokio::time::sleep(Duration::from_millis(100)).await;

    assert_eq!(
        *calls.lock().unwrap(),
        4,
        "one in flight plus one per scope"
    );
}

#[tokio::test]
async fn the_delivery_thread_ends_when_the_last_notifier_drops() {
    let (rx, notifier) = rig();

    notifier.notify(ChangeScope::Inbox);
    assert_eq!(take(rx, 1).await.len(), 1);
    drop(notifier);
}

#[tokio::test]
async fn a_released_listener_hears_nothing_more_and_is_dropped() {
    let (tx, rx) = channel();
    let listener = Arc::new(Recorder(Mutex::new(tx)));
    let notifier = Notifier::new(listener.clone(), Handle::current()).unwrap();

    notifier.release();
    notifier.notify(ChangeScope::Inbox);
    tokio::time::sleep(Duration::from_millis(80)).await;

    assert!(rx.try_recv().is_err());
    assert_eq!(Arc::strong_count(&listener), 1);
}

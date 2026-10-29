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

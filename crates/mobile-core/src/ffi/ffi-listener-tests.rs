use std::sync::Mutex;

use super::*;

#[derive(Default)]
struct Recorder(Mutex<Vec<ChangeScope>>);

impl ClientListener for Recorder {
    fn on_change(&self, scope: ChangeScope) {
        self.0.lock().unwrap().push(scope);
    }
}

fn rig() -> (Arc<Recorder>, Notifier) {
    let recorder = Arc::new(Recorder::default());
    let notifier = Notifier::new(recorder.clone(), Handle::current());

    (recorder, notifier)
}

async fn settle() {
    tokio::time::sleep(Duration::from_millis(20)).await;
}

#[tokio::test(start_paused = true)]
async fn a_burst_becomes_one_call_per_scope() {
    let (recorder, notifier) = rig();

    for _ in 0..50 {
        notifier.notify(ChangeScope::Inbox);
    }

    notifier.notify(ChangeScope::Usage);
    assert!(
        recorder.0.lock().unwrap().is_empty(),
        "nothing before the window"
    );
    settle().await;

    assert_eq!(
        *recorder.0.lock().unwrap(),
        [ChangeScope::Inbox, ChangeScope::Usage]
    );
}

#[tokio::test(start_paused = true)]
async fn a_later_change_opens_a_new_window() {
    let (recorder, notifier) = rig();

    notifier.notify(ChangeScope::Inbox);
    settle().await;
    notifier.notify(ChangeScope::Inbox);
    settle().await;

    assert_eq!(recorder.0.lock().unwrap().len(), 2);
}

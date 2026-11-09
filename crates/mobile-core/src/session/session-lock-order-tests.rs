use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

use markhor_contract::ids::ConversationId;

use crate::cache::cache_outbox::Phase;
use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_delivery_kit::{ORIGIN, command, down, exhaust, rig};
use crate::session::session_core::Session;
use crate::session::session_pairing_kit::{Gate, old_pairing, session_with};

const PATIENCE: Duration = Duration::from_secs(30);

struct Background(Option<tokio::runtime::Runtime>);

impl Drop for Background {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            runtime.shutdown_background();
        }
    }
}

pub(crate) fn on_runtime(workers: usize, body: impl FnOnce()) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(workers)
        .enable_all()
        .build()
        .unwrap();
    let background = Background(Some(runtime));
    let _enter = background.0.as_ref().map(tokio::runtime::Runtime::enter);

    body();
}

pub(crate) fn finishes(name: &'static str, work: impl FnOnce() + Send + 'static) {
    let (done, wait) = channel();

    std::thread::spawn(move || {
        work();
        let _ = done.send(());
    });

    assert!(
        wait.recv_timeout(PATIENCE).is_ok(),
        "{name} hung: lock order"
    );
}

fn strangers(session: &Session, count: usize) {
    let (generation, _) = session.outbox.admission().unwrap();

    for _ in 0..count {
        let item = StoredSend::new(
            ORIGIN.into(),
            "another-pairing".into(),
            ConversationId::new_v7().to_string(),
            command("stranger"),
            Vec::new(),
        );

        session.outbox.add(item, generation).unwrap();
    }
}

#[test]
fn the_delivery_worker_and_the_claim_fence_never_deadlock() {
    on_runtime(2, || {
        let dir = tempfile::tempdir().unwrap();
        let paired = old_pairing();
        let id = paired.pairing_id.clone();
        let session = session_with(&Gate::holding(&paired), &dir, Some(paired));
        let stop = Arc::new(AtomicBool::new(false));

        strangers(&session, 100);

        let (waker, claimer, flag) = (session.clone(), session.clone(), stop.clone());

        std::thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                waker.wake_delivery();
            }
        });

        finishes("claim fence", move || {
            for _ in 0..3000 {
                let closed = claimer.close_admission();

                claimer.reopen_admission(closed, Some(&id));
            }
        });

        stop.store(true, Ordering::SeqCst);
    });
}

#[tokio::test(start_paused = true)]
async fn wake_and_hold_take_deliveries_before_the_outbox() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("one")).unwrap();
    exhaust().await;

    assert!(rig.posts() > 0);
    assert_eq!(
        rig.session.outbox.pending(ORIGIN).unwrap()[0].phase,
        Phase::Held
    );
}

#[tokio::test]
#[should_panic(expected = "deliveries taken while the outbox lock is held")]
async fn taking_deliveries_under_the_outbox_lock_is_caught() {
    let dir = tempfile::tempdir().unwrap();
    let session = session_with(&Gate::holding(&old_pairing()), &dir, None);
    let _outbox = session.outbox.lock();

    drop(session.deliveries());
}

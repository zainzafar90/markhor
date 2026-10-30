use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

use markhor_contract::ids::ConversationId;

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_delivery_kit::{ORIGIN, command};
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

/* a deadlocked worker must fail the test, not hang the runtime's shutdown */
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

/* a timeout fails the test; a hung thread is left behind, not waited on */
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

/* records of another pairing: the worker looks at every one and delivers none */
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

/* finding 4: the claim's fence and the worker's scan, together on threads */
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

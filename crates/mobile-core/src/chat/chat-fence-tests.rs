use std::sync::Arc;
use std::time::Duration;

use crate::chat::chat_delivery_kit::{command, down, rig};
use crate::ffi::ffi_error::CoreError;
use crate::wire::wire_stub::{Stub, gone};
use crate::wire::wire_transport::Transport;

/* the test holds the state lock so the worker waits inside the fence */
#[tokio::test(flavor = "multi_thread")]
async fn a_wipe_after_the_fence_rejects_the_write() {
    let rig = rig(|_, _| down());
    let (item, generation) = rig.ctx.stored(command("late")).unwrap();
    let ctx = Arc::clone(&rig.ctx);
    let held = rig.session.lock();
    let worker = std::thread::spawn(move || ctx.persist_send(&item, generation));

    std::thread::sleep(Duration::from_millis(300));
    rig.session.outbox.wipe().unwrap();
    drop(held);

    assert!(matches!(worker.join().unwrap(), Err(CoreError::Unpaired)));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_snapshot_is_never_saved_under_a_newer_cache_epoch() {
    let rig = rig(|_, _| down());
    let before = rig.session.lock().epoch;

    rig.session.chat_cache.begin(before);

    let ctx = Arc::clone(&rig.ctx);
    let held = rig.ctx.lock();
    let worker = std::thread::spawn(move || ctx.save_cache());

    std::thread::sleep(Duration::from_millis(300));

    let next = rig
        .session
        .install(Some(Arc::new(Transport::Stub(Stub::new(|_, _| gone(404))))));

    rig.session.chat_cache.begin(next);
    drop(held);
    worker.join().unwrap();
    std::thread::sleep(Duration::from_millis(300));

    assert!(!rig.dir.path().join("chat-blocks.json").exists());
}

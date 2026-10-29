use std::sync::Arc;
use std::time::Duration;

use crate::chat::chat_delivery_kit::{accepted, command, down, exhaust, rig};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_events::LiveEvents;
use crate::stream::stream_source::StreamEvents;
use crate::wire::wire_stub::{Stub, gone};
use crate::wire::wire_transport::Transport;

#[tokio::test(start_paused = true)]
async fn a_reconnect_during_the_backoff_re_arms_the_same_send_when_the_loop_ends() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let sent = command("later");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let epoch = rig.session.lock().epoch;

    LiveEvents(rig.session.clone(), epoch).on_connection(ConnectionState::Connected);
    exhaust().await;

    assert_eq!(rig.state_of(&id), Some(SendState::Sent));
    assert!(
        rig.commands()
            .iter()
            .all(|body| body.contains(&id.to_string()))
    );
}

/* the test holds the state lock so the worker waits inside the fence */
#[tokio::test(flavor = "multi_thread")]
async fn a_wipe_after_the_fence_rejects_the_write() {
    let rig = rig(|_, _| down());
    let item = rig.ctx.stored(command("late")).unwrap();
    let ctx = Arc::clone(&rig.ctx);
    let held = rig.session.lock();
    let worker = std::thread::spawn(move || ctx.persist_send(&item));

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

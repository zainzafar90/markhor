use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::cache::cache_outbox::Phase;
use crate::chat::chat_delivery_kit::{ORIGIN, accepted, command, down, exhaust, rig};
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::session::session_events::LiveEvents;
use crate::stream::stream_source::StreamEvents;

#[tokio::test(start_paused = true)]
async fn a_returning_connection_only_wakes_the_worker_and_never_sends_a_held_record() {
    let rig = rig(|_, _| down());
    let sent = command("later");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));

    let posts = rig.posts();
    let epoch = rig.session.lock().epoch;

    LiveEvents(rig.session.clone(), epoch).on_connection(ConnectionState::Connected);
    exhaust().await;

    assert_eq!(rig.posts(), posts);
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));
    assert_eq!(
        rig.session.outbox.pending(ORIGIN).unwrap()[0].phase,
        Phase::Held
    );
}

#[tokio::test(start_paused = true)]
async fn a_retry_that_cannot_be_written_leaves_the_record_held_on_disk() {
    let rig = rig(|_, _| down());
    let sent = command("keep");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    /* a blocked temp file fails every write */
    std::fs::create_dir(rig.dir.path().join("outbox.json.tmp")).unwrap();

    let retried = rig
        .ctx
        .resolve_real(&id.to_string(), SendResolution::Retry)
        .await;

    assert!(retried.is_err());
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));
    assert!(
        std::fs::read_to_string(rig.dir.path().join("outbox.json"))
            .unwrap()
            .contains("held")
    );
}

#[tokio::test(start_paused = true)]
async fn retrying_a_held_send_twice_keeps_one_id_and_delivers_once_the_server_answers() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let sent = command("same");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    for _ in 0..2 {
        let used = rig
            .ctx
            .resolve_real(&id.to_string(), SendResolution::Retry)
            .await
            .unwrap();

        assert_eq!(used, id.to_string());
    }

    exhaust().await;

    assert_eq!(rig.state_of(&id), Some(SendState::Queued));
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert!(
        rig.commands()
            .iter()
            .all(|body| body.contains(&id.to_string()))
    );
    assert_eq!(rig.commands().len(), 9);
}

#[tokio::test(start_paused = true)]
async fn a_wake_cannot_land_between_the_wake_check_and_the_hold() {
    let rig = rig(|_, _| down());
    let blocked = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&blocked);

    crate::chat::chat_delivery_probe::on_gap(move |session| {
        /* a wake needs this lock: it must wait for the hold to finish */
        seen.store(session.deliveries.try_lock().is_err(), Ordering::SeqCst);
    });

    rig.ctx.queue_pending(command("racing")).unwrap();
    exhaust().await;

    assert!(blocked.load(Ordering::SeqCst), "the gap is serialized");
    assert_eq!(
        rig.session.outbox.pending(ORIGIN).unwrap()[0].phase,
        Phase::Held
    );
}

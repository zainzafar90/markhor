use std::time::Duration;

use crate::chat::chat_delivery_kit::{ORIGIN, accepted, command, down, exhaust, rig};
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

async fn pause(seconds: u64) {
    tokio::time::sleep(Duration::from_secs(seconds)).await;
}

#[tokio::test(start_paused = true)]
async fn unpairing_stops_an_old_retry_before_its_next_attempt() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("hi")).unwrap();
    pause(2).await;

    let before = rig.posts();

    assert!(before >= 1);
    rig.session.forget().unwrap();
    exhaust().await;

    assert_eq!(rig.posts(), before);
}

#[tokio::test(start_paused = true)]
async fn a_changed_origin_stops_delivery_even_without_a_new_generation() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("hi")).unwrap();
    pause(2).await;

    let before = rig.posts();

    rig.session.lock().pairing.as_mut().unwrap().origin = "https://other.test".into();
    exhaust().await;

    assert_eq!(rig.posts(), before);
}

#[tokio::test(start_paused = true)]
async fn cancelling_an_unconfirmed_send_keeps_it_as_may_have_run_and_stops_replay() {
    let rig = rig(|_, _| down());
    let sent = command("maybe");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));

    let after = rig.posts();

    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Cancel)
        .await
        .unwrap();
    rig.session.restore_outbox();
    exhaust().await;

    assert_eq!(rig.state_of(&id), Some(SendState::DispatchUnknown));
    assert_eq!(rig.posts(), after);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert_eq!(rig.session.outbox.records(ORIGIN).unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn cancelling_mid_retry_fences_the_loop() {
    let rig = rig(|_, _| down());
    let sent = command("mid");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    pause(2).await;

    let before = rig.posts();

    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Cancel)
        .await
        .unwrap();
    exhaust().await;

    assert_eq!(rig.posts(), before);
    assert_eq!(rig.state_of(&id), Some(SendState::DispatchUnknown));
}

#[tokio::test(start_paused = true)]
async fn send_as_new_uses_a_fresh_id_and_closes_the_unknown_one() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let sent = command("again");
    let old = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    rig.ctx
        .resolve_real(&old.to_string(), SendResolution::Cancel)
        .await
        .unwrap();

    let used = rig
        .ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await
        .unwrap();

    exhaust().await;

    assert_ne!(used, old.to_string());
    assert!(rig.commands().last().unwrap().contains(&used));
    assert_eq!(rig.state_of(&old), Some(SendState::CancelledUnknown));
}

#[tokio::test(start_paused = true)]
async fn mark_done_on_a_local_unknown_closes_it_without_sending() {
    let rig = rig(|_, _| down());
    let sent = command("done");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Cancel)
        .await
        .unwrap();

    let posts = rig.posts();

    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::MarkDone)
        .await
        .unwrap();

    assert_eq!(rig.state_of(&id), Some(SendState::Sent));
    assert_eq!(rig.posts(), posts);
}

#[tokio::test(start_paused = true)]
async fn a_new_pairing_never_receives_an_old_retry() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("old")).unwrap();
    pause(2).await;

    let newer = Stub::new(|_, _| down());
    let seen = std::sync::Arc::clone(&newer.seen);

    rig.session
        .install(Some(std::sync::Arc::new(Transport::Stub(newer))));
    rig.session.lock().pairing_gen += 1;
    exhaust().await;

    assert!(seen.lock().unwrap().is_empty());
}

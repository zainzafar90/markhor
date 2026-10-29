use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use zenro_contract::command::CommandStatus;
use zenro_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, Rig, accepted, command, down, exhaust, rig};
use crate::chat::chat_open::open;
use crate::chat::chat_resolve_bind_tests::{put, row_state, script, server_block};
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;

#[tokio::test(start_paused = true)]
async fn a_cancelled_unknown_keeps_may_have_run_but_a_queued_cancel_does_not() {
    let rig = rig(script(Arc::new(AtomicBool::new(true))));
    let unknown = server_block(&rig, "maybe", CommandStatus::DispatchUnknown);

    rig.ctx
        .resolve_real(&unknown.to_string(), SendResolution::Cancel)
        .await
        .unwrap();
    put(&rig, unknown, "maybe", CommandStatus::Cancelled);
    assert_eq!(
        row_state(&rig.ctx, &unknown),
        Some(SendState::CancelledUnknown)
    );

    let queued = server_block(&rig, "never ran", CommandStatus::Queued);

    rig.ctx
        .resolve_real(&queued.to_string(), SendResolution::Cancel)
        .await
        .unwrap();
    put(&rig, queued, "never ran", CommandStatus::Cancelled);
    assert_eq!(row_state(&rig.ctx, &queued), Some(SendState::Cancelled));
}

#[tokio::test(start_paused = true)]
async fn the_uncertainty_survives_a_relaunch() {
    let rig = rig(script(Arc::new(AtomicBool::new(true))));
    let unknown = server_block(&rig, "maybe", CommandStatus::DispatchUnknown);

    rig.ctx
        .resolve_real(&unknown.to_string(), SendResolution::Cancel)
        .await
        .unwrap();

    let reopened = open(rig.session.clone(), CHAT).unwrap();

    assert!(
        reopened
            .lock()
            .live
            .uncertain
            .contains(&unknown.to_string())
    );
}

async fn disowned(rig: &Rig, text: &str) -> CommandId {
    let sent = command(text);
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Cancel)
        .await
        .unwrap();

    id
}

#[tokio::test(start_paused = true)]
async fn resolving_a_local_unknown_keeps_a_durable_row_with_its_text() {
    let rig = rig(|_, _| down());
    let cancelled = disowned(&rig, "one").await;
    let done = disowned(&rig, "two").await;

    rig.ctx
        .resolve_real(&cancelled.to_string(), SendResolution::Cancel)
        .await
        .unwrap();
    rig.ctx
        .resolve_real(&done.to_string(), SendResolution::MarkDone)
        .await
        .unwrap();

    let reopened = open(rig.session.clone(), CHAT).unwrap();
    let state = reopened.lock();
    let shown = |id: &CommandId| {
        state
            .live
            .pending
            .iter()
            .find(|each| each.command.command_id == *id)
            .map(|each| (each.state, each.command.text.clone()))
    };

    assert_eq!(
        shown(&cancelled),
        Some((SendState::CancelledUnknown, "one".into()))
    );
    assert_eq!(shown(&done), Some((SendState::Sent, "two".into())));
}

#[tokio::test(start_paused = true)]
async fn a_local_unknown_sent_again_binds_one_replacement_and_keeps_its_row() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let old = disowned(&rig, "again").await;
    let id = old.to_string();
    let first = rig.ctx.resolve_real(&id, SendResolution::SendAsNew).await;
    let second = rig.ctx.resolve_real(&id, SendResolution::SendAsNew).await;

    exhaust().await;

    assert!(first.is_ok() && second.is_err());
    assert_eq!(rig.state_of(&old), Some(SendState::CancelledUnknown));
    assert_eq!(
        rig.commands()
            .iter()
            .filter(|b| b.contains("again"))
            .count(),
        9
    );
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_send_stays_cancelled_after_a_relaunch_and_a_reconnect() {
    let rig = rig(|_, _| down());
    let id = disowned(&rig, "stop").await;
    let posts = rig.posts();
    let reopened = open(rig.session.clone(), CHAT).unwrap();

    rig.session.restore_outbox();
    exhaust().await;

    assert_eq!(rig.posts(), posts);
    assert_eq!(
        reopened.lock().live.pending[0].state,
        SendState::DispatchUnknown
    );
    assert_eq!(rig.state_of(&id), Some(SendState::DispatchUnknown));
}

#[tokio::test(start_paused = true)]
async fn a_copy_taken_before_the_cancel_cannot_restart_the_send() {
    let rig = rig(|_, _| down());
    let sent = command("late");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    let stale = rig.session.outbox.pending(ORIGIN).unwrap();

    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Cancel)
        .await
        .unwrap();

    let before = rig.posts();
    let generation = rig.session.lock().pairing_gen;

    rig.session.run_outbox_item(stale[0].clone(), generation);
    exhaust().await;

    assert_eq!(rig.posts(), before);
}

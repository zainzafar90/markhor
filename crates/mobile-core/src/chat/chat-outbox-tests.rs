use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{ORIGIN, Rig, accepted, command, down, exhaust, ok, rig};
use crate::chat::chat_delivery_pages_kit::server_has;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;

pub(crate) fn held(rig: &Rig, id: &CommandId) -> bool {
    rig.session
        .outbox
        .pending(ORIGIN)
        .unwrap()
        .iter()
        .any(|each| each.command.command_id == *id)
}

pub(crate) async fn held_send(rig: &Rig, text: &str) -> CommandId {
    let sent = command(text);
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));

    id
}

#[tokio::test(start_paused = true)]
async fn a_sync_that_shows_the_command_ends_the_phones_copy() {
    let rig = rig(|_, _| down());
    let id = held_send(&rig, "arrived late").await;

    server_has(&rig, id, "arrived late", CommandStatus::Running);

    assert!(!held(&rig, &id));
    assert_eq!(rig.state_of(&id), None);
}

#[tokio::test(start_paused = true)]
async fn past_200_unacknowledged_sends_a_new_one_is_refused_and_nothing_is_evicted() {
    let rig = rig(|_, _| down());
    let first = command("first");
    let first_id = first.command_id;

    rig.ctx.queue_pending(first).unwrap();

    for n in 1..200 {
        rig.ctx.queue_pending(command(&format!("m{n}"))).unwrap();
    }

    let refused = rig.ctx.queue_pending(command("one too many"));

    assert!(matches!(refused, Err(CoreError::Invalid { .. })));
    assert_eq!(rig.session.outbox.pending(ORIGIN).unwrap().len(), 200);
    assert!(held(&rig, &first_id));
}

#[tokio::test(start_paused = true)]
async fn send_again_is_the_only_follow_up_a_dispatch_unknown_row_makes() {
    let rig = rig(|request, _| match request.path.ends_with("/resolve") {
        true => ok(r#"{"environment_id":"01920000-0000-7000-8000-000000000001"}"#),
        false => accepted(),
    });
    let old = CommandId::new_v7();

    server_has(&rig, old, "x", CommandStatus::DispatchUnknown);
    assert!(
        rig.ctx
            .resolve_real(&old.to_string(), SendResolution::Discard)
            .await
            .is_err()
    );
    assert_eq!(rig.posts(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_reopened_chat_shows_deliver_as_sending_and_held_as_not_confirmed() {
    let rig = rig(|_, _| down());
    let held_id = held_send(&rig, "held").await;
    let waiting = command("waiting");
    let waiting_id = waiting.command_id;
    let (item, generation) = rig.ctx.stored(waiting).unwrap();

    rig.session.outbox.add(item, generation).unwrap();

    let reopened =
        crate::chat::chat_open::open(rig.session.clone(), crate::chat::chat_delivery_kit::CHAT)
            .unwrap();
    let state = reopened.lock();
    let shown = |id: &CommandId| {
        state
            .live
            .pending
            .iter()
            .find(|each| each.command.command_id == *id)
            .map(|each| each.state)
    };

    assert_eq!(shown(&held_id), Some(SendState::Unconfirmed));
    assert_eq!(shown(&waiting_id), Some(SendState::Sending));
}

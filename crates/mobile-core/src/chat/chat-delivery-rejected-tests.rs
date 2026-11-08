use std::sync::Arc;

use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, Rig, command, down, exhaust, rig};
use crate::chat::chat_handle::ChatHandle;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::{QueuedMessage, SendResolution};
use crate::wire::wire_request::Reply;

const HUB_ONLY: &str = include_str!("../../../contract/fixtures/reply-error-hub-only.json");

fn refused() -> Result<Reply, String> {
    Ok(Reply {
        status: 403,
        body: HUB_ONLY.to_owned(),
        retry_after_ms: None,
    })
}

fn queued_message(rig: &Rig) -> QueuedMessage {
    let handle = ChatHandle {
        ctx: Arc::clone(&rig.ctx),
    };

    handle
        .composer_state(String::new(), 0)
        .unwrap()
        .queued
        .remove(0)
}

#[tokio::test(start_paused = true)]
async fn a_refused_send_shows_its_reason_and_only_discard() {
    let rig = rig(|_, _| refused());
    let sent = command("hi");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    let shown = queued_message(&rig);

    assert_eq!(rig.state_of(&id), Some(SendState::Rejected));
    assert_eq!(shown.state, SendState::Rejected);
    assert_eq!(shown.resolutions, vec![SendResolution::Discard]);
    assert!(shown.problem.unwrap().starts_with("only the hub"));
}

#[tokio::test(start_paused = true)]
async fn retrying_a_refused_send_is_not_possible() {
    let rig = rig(|_, _| refused());
    let sent = command("hi");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    assert!(rig.session.outbox.retry(&id.to_string()).is_err());
    assert_eq!(rig.posts(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_refused_send_stays_refused_after_reopening() {
    let rig = rig(|_, _| refused());

    rig.ctx.queue_pending(command("hi")).unwrap();
    exhaust().await;

    let saved = rig.session.outbox.pending(ORIGIN).unwrap();
    let reopened = crate::chat::chat_open::open(rig.session.clone(), CHAT).unwrap();

    assert!(saved[0].rejected.is_some());
    assert_eq!(reopened.lock().live.pending[0].state, SendState::Rejected);
}

#[tokio::test(start_paused = true)]
async fn an_unknown_outcome_still_offers_retry() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("hi")).unwrap();
    exhaust().await;

    let shown = queued_message(&rig);

    assert_eq!(shown.state, SendState::Unconfirmed);
    assert_eq!(
        shown.resolutions,
        vec![SendResolution::Retry, SendResolution::Discard]
    );
    assert_eq!(shown.problem, None);
}

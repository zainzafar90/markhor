use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, Rig, accepted, command, exhaust, ok, rig};
use crate::chat::chat_delivery_pages_kit::{page_of, row_state, server_has, user_block};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
use crate::ffi::ffi_records_composer::SendResolution;
use crate::wire::wire_request::{Reply, Request};
use crate::wire::wire_stub::gone;

const NEW_ID: &str = "01920000-0000-7000-8000-00000000c0a1";
const ENV: &str = "01920000-0000-7000-8000-000000000001";

fn again(request: &Request, _: usize) -> Result<Reply, String> {
    match request.path.ends_with("/send-again") {
        true => ok(&format!(
            r#"{{"command_id":"{NEW_ID}","environment_id":"{ENV}"}}"#
        )),
        false => accepted(),
    }
}

fn sent_to(rig: &Rig, tail: &str) -> usize {
    rig.seen
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.path.ends_with(tail))
        .count()
}

#[tokio::test(start_paused = true)]
async fn send_again_asks_the_server_and_never_submits_from_the_phone() {
    let rig = rig(again);
    let old = CommandId::new_v7();

    server_has(&rig, old, "run the tests", CommandStatus::DispatchUnknown);

    let id = old.to_string();
    let (first, second) = tokio::join!(
        rig.ctx.resolve_real(&id, SendResolution::SendAsNew),
        rig.ctx.resolve_real(&id, SendResolution::SendAsNew),
    );

    exhaust().await;

    assert_eq!(first.unwrap(), NEW_ID, "the server's id comes back");
    assert_eq!(second.unwrap(), NEW_ID);
    assert_eq!(sent_to(&rig, "/send-again"), 2);
    assert_eq!(sent_to(&rig, "/resolve"), 0, "no client-side cancel");
    assert_eq!(rig.posts(), 0, "no client-side submit");
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn retry_on_a_failed_run_asks_the_server_too() {
    let rig = rig(again);
    let failed = CommandId::new_v7();

    server_has(&rig, failed, "build it", CommandStatus::Failed);

    let used = rig
        .ctx
        .resolve_real(&failed.to_string(), SendResolution::Retry)
        .await
        .unwrap();

    assert_eq!(used, NEW_ID);
    assert_eq!(sent_to(&rig, "/send-again"), 1);
    assert_eq!(rig.posts(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_refused_send_again_surfaces_and_creates_nothing_locally() {
    let rig = rig(|request, _| match request.path.ends_with("/send-again") {
        true => gone(500),
        false => accepted(),
    });
    let old = CommandId::new_v7();

    server_has(&rig, old, "again", CommandStatus::DispatchUnknown);

    let result = rig
        .ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await;

    assert!(result.is_err());
    assert_eq!(rig.posts(), 0);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

fn unknown_ack(request: &Request, count: usize) -> Result<Reply, String> {
    if !request.path.ends_with("/commands") {
        return again(request, count);
    }

    let body = include_str!("../../../contract/fixtures/reply-accepted.json")
        .replace(r#""status": "queued""#, r#""status": "dispatch_unknown""#);

    ok(&body)
}

#[tokio::test(start_paused = true)]
async fn an_acknowledgement_with_dispatch_unknown_shows_its_actions() {
    let rig = rig(unknown_ack);
    let sent = command("replayed");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    assert_eq!(rig.state_of(&id), Some(SendState::DispatchUnknown));

    let used = rig
        .ctx
        .resolve_real(&id.to_string(), SendResolution::SendAsNew)
        .await
        .unwrap();

    assert_eq!(used, NEW_ID, "the actions work before any reload");
}

#[tokio::test(start_paused = true)]
async fn a_retried_failed_message_drops_its_retry_link() {
    let rig = rig(again);
    let failed = CommandId::new_v7();

    server_has(&rig, failed, "build it", CommandStatus::Failed);
    assert_eq!(row_state(&rig, &failed), Some(SendState::Failed));

    rig.ctx
        .resolve_real(&failed.to_string(), SendResolution::Retry)
        .await
        .unwrap();

    assert_eq!(row_state(&rig, &failed), Some(SendState::Sent));

    /* a refetch of the same page keeps it */
    server_has(&rig, failed, "build it", CommandStatus::Failed);

    assert_eq!(row_state(&rig, &failed), Some(SendState::Sent));
}

#[tokio::test(start_paused = true)]
async fn after_a_relaunch_a_retried_message_shows_no_retry_link() {
    let rig = rig(again);
    let failed = CommandId::new_v7();

    server_has(&rig, failed, "build it", CommandStatus::Failed);
    rig.ctx
        .resolve_real(&failed.to_string(), SendResolution::Retry)
        .await
        .unwrap();

    let reopened = open(rig.session.clone(), CHAT).unwrap();

    reopened.install_page(page_of(&[user_block(
        failed,
        "build it",
        CommandStatus::Failed,
    )]));

    let shown = match reopened.lock().rows.get(&format!("cmd:{failed}")) {
        Some(row) => match &row.body {
            RowBody::User { state, .. } => Some(*state),
            _ => None,
        },
        None => None,
    };

    assert_eq!(shown, Some(SendState::Sent));
}

#[tokio::test(start_paused = true)]
async fn cached_rows_show_no_retry_link_for_an_already_retried_message() {
    let rig = rig(again);
    let failed = CommandId::new_v7();

    server_has(&rig, failed, "build it", CommandStatus::Failed);
    rig.ctx
        .resolve_real(&failed.to_string(), SendResolution::Retry)
        .await
        .unwrap();

    let epoch = rig.session.lock().epoch;

    rig.session.chat_cache.begin(epoch);
    rig.ctx.save_cache();

    let file = rig.dir.path().join("chat-blocks.json");

    while !file.exists() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    let reopened = open(rig.session.clone(), CHAT).unwrap();
    let shown = match reopened.lock().rows.get(&format!("cmd:{failed}")) {
        Some(row) => match &row.body {
            RowBody::User { state, .. } => Some(*state),
            _ => None,
        },
        None => None,
    };

    assert_eq!(shown, Some(SendState::Sent), "before any page fetch");
}

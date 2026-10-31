use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{Rig, command, down, exhaust, ok, rig_with_pages};
use crate::chat::chat_delivery_pages_kit::{page_of, row_state, user_block};
use crate::chat::chat_outbox_tests::{held, held_send};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::session::session_core::Session;
use crate::wire::wire_stub::gone;

const ABANDONED: &str = r#"{"outcome":"abandoned"}"#;
const EXISTS: &str = r#"{"outcome":"exists","status":"queued"}"#;

async fn discard(rig: &Rig, id: &CommandId) -> Result<(), CoreError> {
    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Discard)
        .await
        .map(|_| ())
}

fn abandons(rig: &Rig) -> usize {
    rig.seen
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.path.ends_with("/abandon"))
        .count()
}

#[tokio::test(start_paused = true)]
async fn discarding_an_abandoned_send_removes_the_record_and_the_row() {
    let rig = rig_with_pages(|request, _| match request.path.ends_with("/abandon") {
        true => ok(ABANDONED),
        false => down(),
    });
    let id = held_send(&rig, "never arrived").await;

    discard(&rig, &id).await.unwrap();

    assert_eq!(abandons(&rig), 1);
    assert!(!held(&rig, &id));
    assert_eq!(rig.state_of(&id), None);
}

#[tokio::test(start_paused = true)]
async fn discarding_a_send_the_server_holds_makes_it_server_tracked() {
    let sent = command("it did arrive");
    let id = sent.command_id;
    let page = page_of(&[user_block(id, "it did arrive", CommandStatus::Queued)]);
    let arrived = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&arrived);
    let rig = rig_with_pages(move |request, _| {
        if request.path.contains("/blocks") {
            let page = if seen.load(Ordering::SeqCst) {
                page.clone()
            } else {
                page_of(&[])
            };

            return ok(&serde_json::to_string(&page).unwrap());
        }

        if request.path.ends_with("/abandon") {
            seen.store(true, Ordering::SeqCst);

            return ok(EXISTS);
        }

        down()
    });

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    discard(&rig, &id).await.unwrap();
    exhaust().await;

    assert!(!held(&rig, &id));
    assert_eq!(row_state(&rig, &id), Some(SendState::Queued));
    assert_eq!(rig.state_of(&id), None);
}

#[tokio::test(start_paused = true)]
async fn a_discard_that_cannot_reach_the_server_keeps_the_record_and_says_so() {
    let rig = rig_with_pages(|request, _| match request.path.ends_with("/abandon") {
        true => gone(500),
        false => down(),
    });
    let id = held_send(&rig, "keep me").await;
    let result = discard(&rig, &id).await;

    assert!(
        matches!(&result, Err(CoreError::Invalid { reason }) if reason == "Could not check. Try again."),
        "{result:?}"
    );
    assert!(held(&rig, &id));
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));
}

#[tokio::test(start_paused = true)]
async fn a_retry_during_an_outstanding_discard_is_refused_and_the_discard_completes() {
    let session: Arc<OnceLock<Arc<Session>>> = Arc::default();
    let hook = Arc::clone(&session);
    let refused = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&refused);
    let rig = rig_with_pages(move |request, _| {
        if !request.path.ends_with("/abandon") {
            return down();
        }

        let session = hook.get().unwrap();
        let id = request.path.split('/').nth_back(1).unwrap().to_owned();

        seen.store(session.outbox.retry(&id).is_err(), Ordering::SeqCst);
        ok(ABANDONED)
    });

    session.set(Arc::clone(&rig.session)).ok();

    let id = held_send(&rig, "raced").await;

    discard(&rig, &id).await.unwrap();

    assert!(refused.load(Ordering::SeqCst), "retry was refused");
    assert!(!held(&rig, &id), "the discard removed the record");
}

#[tokio::test(start_paused = true)]
async fn a_failed_discard_lets_retry_act_again() {
    let rig = rig_with_pages(|request, _| match request.path.ends_with("/abandon") {
        true => gone(500),
        false => down(),
    });
    let id = held_send(&rig, "keep me").await;

    assert!(discard(&rig, &id).await.is_err());
    assert!(rig.session.outbox.retry(&id.to_string()).unwrap());
}

#[tokio::test(start_paused = true)]
async fn an_exists_answer_shows_the_servers_state_even_if_the_reload_fails() {
    let rig = rig_with_pages(|request, _| match request.path.ends_with("/abandon") {
        true => ok(r#"{"outcome":"exists","status":"dispatch_unknown"}"#),
        false => down(),
    });
    let id = held_send(&rig, "it may have run").await;

    discard(&rig, &id).await.unwrap();
    exhaust().await;

    assert!(!held(&rig, &id), "the local record is gone");
    assert_eq!(rig.state_of(&id), Some(SendState::DispatchUnknown));
}

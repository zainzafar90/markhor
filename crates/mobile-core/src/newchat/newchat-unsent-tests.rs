use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::cache::cache_outbox::Phase;
use crate::chat::chat_open::open;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, Rig, accepted, created, down, exhaust, rig, settle};
use crate::wire::wire_request::Reply;

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
}

fn switched() -> (Arc<AtomicBool>, Rig) {
    let up = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&up);
    let rig = rig(
        move |request, _| match request.path.ends_with("/commands") {
            true => accepted(),
            false if flag.load(Ordering::SeqCst) => created(),
            false => down(),
        },
    );

    (up, rig)
}

#[tokio::test(start_paused = true)]
async fn an_unconfirmed_create_is_kept_held_and_shown_as_unsent() {
    let (_up, rig) = switched();
    let result = rig.session.create_chat(input()).await;

    exhaust().await;

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();
    let cards = rig.session.inbox_snapshot().cards;

    assert!(matches!(result, Err(CoreError::Offline { .. })));
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].phase, kept[0].stalled), (Phase::Held, false));
    assert!(kept[0].create.is_some() && !kept[0].in_flight);
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].id, kept[0].conversation_id);
    assert_eq!(cards[0].status, CardStatus::Failed);
}

#[tokio::test(start_paused = true)]
async fn a_failure_the_sheet_showed_waits_for_the_user_not_a_reconnect() {
    let (up, rig) = switched();
    let edited =
        NewChat::parse(None, AgentKind::Claude, "edited words".into(), Vec::new()).unwrap();

    let _ = rig.session.create_chat(input()).await;
    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    up.store(true, Ordering::SeqCst);
    rig.session.create_chat(edited).await.unwrap();
    rig.session.reopen_stalled();
    rig.session.wake_delivery();
    settle().await;

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert_eq!(rig.commands().len(), 1, "only the edited chat starts");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].id(), held.id());
    assert_eq!(kept[0].phase, Phase::Held);
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_creates_a_chat_the_worker_stalled_once_with_the_same_ids() {
    let (up, rig) = switched();

    let _ = rig.session.create_chat(input()).await;
    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    rig.session.outbox.retry(&held.id()).unwrap();

    let attempt = rig.session.outbox.attempt_of(&held.id()).unwrap();

    rig.session
        .outbox
        .hold_unconfirmed(&held.id(), attempt)
        .unwrap();
    up.store(true, Ordering::SeqCst);
    rig.session.reopen_stalled();
    rig.session.wake_delivery();
    settle().await;

    let creates = rig.creates();
    let sent = rig.commands();

    assert!(
        creates
            .iter()
            .all(|each| each["conversation_id"] == held.conversation_id.as_str())
    );
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["command_id"], held.id().as_str());
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert!(rig.session.inbox_snapshot().cards.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_user_stop_is_not_reopened_by_a_reconnect() {
    let (_up, rig) = switched();

    let _ = rig.session.create_chat(input()).await;

    let record = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    rig.session.outbox.retry(&record.id()).unwrap();
    rig.session.outbox.hold(&record.id(), None).unwrap();
    rig.session.reopen_stalled();

    assert_eq!(
        rig.session.outbox.pending(ORIGIN).unwrap()[0].phase,
        Phase::Held
    );
}

#[tokio::test(start_paused = true)]
async fn retry_on_the_held_chat_creates_it_and_discard_asks_nobody() {
    let (up, rig) = switched();

    let _ = rig.session.create_chat(input()).await;

    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();

    up.store(true, Ordering::SeqCst);
    ctx.resolve_real(&held.id(), SendResolution::Retry)
        .await
        .unwrap();
    settle().await;

    assert_eq!(rig.commands().len(), 1);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());

    let (_up, rig) = switched();

    let _ = rig.session.create_chat(input()).await;

    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();

    ctx.resolve_real(&held.id(), SendResolution::Discard)
        .await
        .unwrap();

    let asked = rig
        .seen
        .lock()
        .unwrap()
        .iter()
        .any(|each| each.path.contains("abandon"));

    assert!(!asked && rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert!(rig.session.inbox_snapshot().cards.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_held_chat_reads_its_page_once_it_exists() {
    let (up, rig) = switched();

    let _ = rig.session.create_chat(input()).await;

    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();

    exhaust().await;

    let reads = || {
        rig.seen
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.path.contains("/blocks"))
            .count()
    };
    let before = reads();

    up.store(true, Ordering::SeqCst);
    ctx.resolve_real(&held.id(), SendResolution::Retry)
        .await
        .unwrap();
    settle().await;

    assert!(reads() > before);
}

#[tokio::test(start_paused = true)]
async fn a_refused_create_leaves_nothing_behind() {
    let rig = rig(|_, _| {
        Ok(Reply {
            status: 403,
            body: include_str!("../../../contract/fixtures/reply-error-hub-only.json").to_owned(),
            retry_after_ms: None,
        })
    });
    let result = rig.session.create_chat(input()).await;

    exhaust().await;

    assert!(result.is_err());
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

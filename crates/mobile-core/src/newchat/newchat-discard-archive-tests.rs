use std::sync::Arc;

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, Rig, down, exhaust, not_found, rig};
use crate::wire::wire_stub::ok;

const ARCHIVED: &str = include_str!("../../../contract/fixtures/reply-archive.json");

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
}

fn archives(rig: &Rig) -> usize {
    rig.seen
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.path.ends_with("/archive"))
        .count()
}

async fn held_create(rig: &Rig) -> StoredSend {
    let _ = rig.session.create_chat(input()).await;

    exhaust().await;

    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    assert_eq!(held.phase, Phase::Held);

    held
}

#[tokio::test(start_paused = true)]
async fn discarding_an_unconfirmed_create_archives_a_chat_that_landed() {
    let rig = rig(|request, _| match request.path.ends_with("/archive") {
        true => ok(ARCHIVED),
        false => down(),
    });
    let held = held_create(&rig).await;
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();

    ctx.resolve_real(&held.id(), SendResolution::Discard)
        .await
        .unwrap();

    assert_eq!(archives(&rig), 1);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_absent_chat_needs_no_archive_and_the_discard_finishes() {
    let rig = rig(|request, _| match request.path.ends_with("/archive") {
        true => not_found(),
        false => down(),
    });
    let held = held_create(&rig).await;
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();

    ctx.resolve_real(&held.id(), SendResolution::Discard)
        .await
        .unwrap();

    assert_eq!(archives(&rig), 1);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_unreachable_server_keeps_the_record_so_discard_can_be_retried() {
    let rig = rig(|_, _| down());
    let held = held_create(&rig).await;
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();
    let result = ctx.resolve_real(&held.id(), SendResolution::Discard).await;

    assert!(result.is_err());
    assert_eq!(rig.session.outbox.pending(ORIGIN).unwrap().len(), 1);
}

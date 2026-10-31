use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, accepted, created, down, exhaust, rig, settle};
use crate::newchat::newchat_unsent_cards::{card_of, note_held};

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_send_that_fails_after_the_chat_exists_waits_for_the_user_and_retries_with_its_id() {
    let up = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&up);
    let rig = rig(
        move |request, _| match request.path.ends_with("/commands") {
            true if flag.load(Ordering::SeqCst) => accepted(),
            true => down(),
            false => created(),
        },
    );
    let chat = rig.session.create_chat(input()).await.unwrap();

    exhaust().await;

    let held = rig.session.outbox.pending(ORIGIN).unwrap();

    assert_eq!(held.len(), 1, "the message is kept, not lost");
    assert_eq!(held[0].phase, Phase::Held);
    assert_eq!(held[0].conversation_id, chat);
    assert_eq!(rig.creates().len(), 1, "no second chat");

    let ctx = open(Arc::clone(&rig.session), &chat).unwrap();
    let command = held[0].id();
    let shown = ctx.lock().live.pending.iter().map(|each| each.state).next();

    assert_eq!(shown, Some(SendState::Unconfirmed));

    up.store(true, Ordering::SeqCst);
    ctx.resolve_real(&command, SendResolution::Retry)
        .await
        .unwrap();
    settle().await;

    let sent: Vec<_> = rig
        .commands()
        .into_iter()
        .filter(|body| body["command_id"] == command.as_str())
        .collect();

    assert!(!sent.is_empty());
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert_eq!(rig.creates().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_held_chat_reads_its_page_once_it_exists() {
    let up = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&up);
    let rig = rig(
        move |request, _| match request.path.ends_with("/commands") {
            true => accepted(),
            false if flag.load(Ordering::SeqCst) => created(),
            false => down(),
        },
    );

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
async fn only_a_held_send_of_an_existing_chat_marks_its_card() {
    let rig = rig(|_, _| down());

    let _ = rig.session.create_chat(input()).await;

    let uncreated = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let harness = uncreated.create.as_ref().unwrap().harness.unwrap();
    let card = card_of(&uncreated, harness);
    let plain = StoredSend {
        create: None,
        ..uncreated.clone()
    };
    let noted = |saved: StoredSend| {
        let mut cards = [card.clone()];

        note_held(&mut cards, &[saved]);
        cards[0].unsent_note.is_some()
    };

    assert!(noted(plain.clone()));
    assert!(!noted(uncreated), "an uncreated chat has its own card");
    assert!(!noted(StoredSend {
        phase: Phase::Deliver,
        ..plain.clone()
    }));
    assert!(!noted(StoredSend {
        conversation_id: "other".into(),
        ..plain
    }));
}

#[tokio::test(start_paused = true)]
async fn the_demo_makes_a_chat_that_lists_and_streams_a_reply() {
    use tokio::runtime::Handle;

    use crate::ffi::ffi_listener::Notifier;
    use crate::session::session_core::Session;
    use crate::session::session_dispatch_kit::Quiet;

    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::demo(Handle::current(), notifier).unwrap();
    let id = session.create_chat(input()).await.unwrap();

    assert!(session.lock().chat(&id).is_some(), "it is in the list");

    let ctx = open(Arc::clone(&session), &id).unwrap();

    tokio::time::sleep(std::time::Duration::from_secs(30)).await;

    let rows = ctx.lock().rows.keys();

    assert!(rows.iter().any(|key| key == "u1"), "the first message");
    assert!(rows.iter().any(|key| key == "a:first"), "the reply");
    assert!(!ctx.lock().running, "the reply finished");
}

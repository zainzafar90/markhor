use std::sync::Arc;

use markhor_contract::ids::ConversationId;

use crate::cache::cache_outbox_record::StoredSend;
use crate::chat::chat_delivery_kit::command;
use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, created, down, exhaust, rig};
use crate::session::session_ids::conversation_id;

#[tokio::test(start_paused = true)]
async fn a_created_chat_missing_from_the_list_opens_as_updating() {
    let rig = rig(|_, _| created());
    let id = ConversationId::new_v7().to_string();
    let ctx = open(Arc::clone(&rig.session), &id).unwrap();
    let handle = ChatHandle { ctx };
    let header = handle.header().expect("a header before the list has it");

    assert!(header.updating);
    assert_eq!(header.status, CardStatus::Working);
    assert_eq!(header.conversation_id, id);
    assert!(handle.composer_state(String::new(), 0).is_ok());
}

#[tokio::test(start_paused = true)]
async fn a_held_first_message_of_an_unlisted_chat_keeps_a_recovery_card() {
    let rig = rig(|_, _| down());
    let input = NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new());

    let _ = rig.session.create_chat(input.unwrap()).await;
    exhaust().await;

    let record = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    assert!(rig.session.outbox.confirm_create(&record).unwrap());
    rig.session.outbox.hold_all().unwrap();

    let cards = rig.session.inbox_snapshot().cards;

    assert_eq!(cards.len(), 1, "the unsent message stays reachable");
    assert_eq!(cards[0].id, record.conversation_id);
    assert_eq!(cards[0].agent, AgentKind::Claude);
}

#[tokio::test(start_paused = true)]
async fn two_held_messages_of_one_unlisted_chat_make_one_recovery_card() {
    let rig = rig(|_, _| down());
    let input = NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new());

    let _ = rig.session.create_chat(input.unwrap()).await;
    exhaust().await;

    let record = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let (generation, pairing_id) = rig.session.outbox.admission().unwrap();
    let twin = StoredSend::new(
        ORIGIN.into(),
        pairing_id,
        record.conversation_id.clone(),
        command("second words"),
        Vec::new(),
    );

    assert!(rig.session.outbox.confirm_create(&record).unwrap());
    rig.session.outbox.add(twin, generation).unwrap();
    rig.session.outbox.hold_all().unwrap();

    let cards = rig.session.inbox_snapshot().cards;

    assert_eq!(cards.len(), 1, "one card per conversation");
}

#[tokio::test(start_paused = true)]
async fn a_listed_chat_with_a_held_create_keeps_the_unsent_notice() {
    let rig = rig(|_, _| down());
    let input = NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new());

    let _ = rig.session.create_chat(input.unwrap()).await;
    exhaust().await;

    let record = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let mut listed = crate::inbox::inbox_kit::unread(1);

    listed.conversation_id = conversation_id(&record.conversation_id).unwrap();
    rig.session.lock().chats.push(listed);

    let cards = rig.session.inbox_snapshot().cards;

    assert_eq!(cards.len(), 1);
    assert!(
        cards[0].unsent_note.is_some(),
        "the unsent text stays flagged"
    );
}

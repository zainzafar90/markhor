use markhor_contract::ids::{CommandId, ConversationId};

use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{Rig, accepted, created, down, exhaust, rig, settle};
use crate::wire::wire_stub::ok;

const ARCHIVED: &str = include_str!("../../../contract/fixtures/reply-archive.json");
const PROJECT: &str = "01920000-0000-7000-8000-000000001001";
const OTHER: &str = "01920000-0000-7000-8000-000000001002";

fn files_input(project: &str) -> NewChat {
    NewChat::for_files(Some(project.into()), AgentKind::Codex, None).unwrap()
}

fn plain(project: &str) -> NewChat {
    NewChat::parse(
        Some(project.into()),
        AgentKind::Codex,
        "hi".into(),
        Vec::new(),
    )
    .unwrap()
}

fn answers() -> Rig {
    rig(|request, _| match request.path.as_str() {
        path if path.ends_with("/archive") => ok(ARCHIVED),
        path if path.ends_with("/commands") => accepted(),
        _ => created(),
    })
}

fn archived(rig: &Rig) -> Vec<String> {
    rig.seen
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.path.ends_with("/archive"))
        .map(|request| request.path.clone())
        .collect()
}

#[tokio::test(start_paused = true)]
async fn leaving_without_a_send_archives_the_staged_chat() {
    let rig = answers();
    let chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();

    rig.session
        .drop_staged_chat(&chat, None, None)
        .await
        .unwrap();

    assert!(archived(&rig)[0].contains(&chat));
    assert!(!rig.session.new_chat.lock().unwrap().has_staged());
}

#[tokio::test(start_paused = true)]
async fn a_send_that_used_the_staged_chat_keeps_it() {
    let rig = answers();
    let chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();

    rig.session
        .drop_staged_chat(&chat, Some(&chat), None)
        .await
        .unwrap();

    assert!(archived(&rig).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_plain_send_after_changed_settings_goes_to_a_fresh_chat() {
    let rig = answers();
    let chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();
    let fresh = rig.session.create_chat(plain(OTHER)).await.unwrap();

    settle().await;

    assert_ne!(fresh, chat);

    rig.session
        .drop_staged_chat(&chat, Some(&fresh), None)
        .await
        .unwrap();

    assert_eq!(archived(&rig).len(), 1);
}

const FILE: &str = "01920000-0000-7000-8000-00000000f001";

fn with_file() -> NewChat {
    NewChat::parse(
        Some(PROJECT.into()),
        AgentKind::Codex,
        "look".into(),
        vec![FILE.into()],
    )
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_chat_owned_by_a_saved_failed_send_is_not_archived() {
    let rig = rig(|request, _| match request.path.as_str() {
        path if path.ends_with("/archive") => ok(ARCHIVED),
        path if path.ends_with("/commands") => accepted(),
        _ => down(),
    });
    let staged = ConversationId::new_v7();
    let (chat, _) = rig.session.new_chat.lock().unwrap().ids_on("k", staged);

    assert_eq!(chat, staged);

    let record = rig
        .session
        .save_intent(
            &with_file(),
            (chat, CommandId::new_v7()),
            &rig.session.pairing_facts().unwrap(),
        )
        .unwrap();

    exhaust().await;
    rig.session
        .drop_staged_chat(&chat.to_string(), None, None)
        .await
        .unwrap();

    assert!(archived(&rig).is_empty());
    assert_eq!(rig.session.uncreated().len(), 1);
    assert_eq!(record.conversation_id, chat.to_string());
}

#[tokio::test(start_paused = true)]
async fn closing_while_the_send_is_in_flight_keeps_the_chat() {
    let rig = answers();
    let chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();
    let file = markhor_contract::ids::AttachmentId(FILE.parse().unwrap());

    rig.session
        .new_chat
        .lock()
        .unwrap()
        .note_file(ConversationId(chat.parse().unwrap()), file);

    let facts = rig.session.pairing_facts().unwrap();
    let input = with_file();
    let key = input.key(&facts.pairing_id);

    /* ids assigned, intent not yet saved */
    let _held = rig.session.new_chat_ids(&facts, &input, &key).unwrap();

    rig.session
        .drop_staged_chat(&chat, None, None)
        .await
        .unwrap();

    assert!(archived(&rig).is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_unsaved_attempt_does_not_keep_the_chat_claimed() {
    let rig = answers();
    let chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();
    let file = markhor_contract::ids::AttachmentId(FILE.parse().unwrap());

    rig.session
        .new_chat
        .lock()
        .unwrap()
        .note_file(ConversationId(chat.parse().unwrap()), file);

    let facts = rig.session.pairing_facts().unwrap();
    let input = with_file();
    let key = input.key(&facts.pairing_id);

    /* save_intent failed: the claim drops with the attempt */
    drop(rig.session.new_chat_ids(&facts, &input, &key).unwrap());
    rig.session
        .drop_staged_chat(&chat, None, None)
        .await
        .unwrap();

    assert_eq!(archived(&rig).len(), 1);
}

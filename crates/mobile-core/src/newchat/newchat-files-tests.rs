use markhor_contract::ids::{AttachmentId, ConversationId};

use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{accepted, created, rig, settle};

const PROJECT: &str = "01920000-0000-7000-8000-000000001001";
const FILE: &str = "01920000-0000-7000-8000-00000000f001";

fn files_input(project: &str) -> NewChat {
    NewChat::for_files(Some(project.into()), AgentKind::Codex, None).unwrap()
}

fn sent(text: &str, project: &str) -> NewChat {
    NewChat::parse(
        Some(project.into()),
        AgentKind::Codex,
        text.into(),
        vec![FILE.into()],
    )
    .unwrap()
}

fn uploaded(rig: &crate::newchat::newchat_kit::Rig, chat: &str, file: &str) {
    let chat = ConversationId(chat.parse().unwrap());
    let file = AttachmentId(file.parse().unwrap());

    rig.session.new_chat.lock().unwrap().note_file(chat, file);
}

fn answers() -> crate::newchat::newchat_kit::Rig {
    rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    })
}

#[test]
fn the_scope_ignores_the_message_and_files() {
    let key = |input: &NewChat| input.files_scope("pairing");

    assert_eq!(key(&files_input(PROJECT)), key(&sent("hi", PROJECT)));
    assert_ne!(
        key(&files_input(PROJECT)),
        key(&NewChat::for_files(None, AgentKind::Codex, None).unwrap())
    );
}

#[tokio::test(start_paused = true)]
async fn files_and_the_first_message_go_to_one_chat() {
    let rig = answers();
    let chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();
    let again = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();

    uploaded(&rig, &chat, FILE);

    let id = rig
        .session
        .create_chat(sent("look at this", PROJECT))
        .await
        .unwrap();

    settle().await;

    assert_eq!(chat, again);
    assert_eq!(id, chat);
    assert!(
        rig.creates()
            .iter()
            .all(|body| body["conversation_id"] == chat.as_str())
    );
    assert_eq!(rig.commands()[0]["attachments"][0], FILE);
}

#[tokio::test(start_paused = true)]
async fn files_without_a_matching_chat_are_refused_before_anything_is_sent() {
    let rig = answers();
    let other = "01920000-0000-7000-8000-000000001002";

    rig.session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();

    assert!(rig.session.create_chat(sent("hi", other)).await.is_err());
    assert!(rig.commands().is_empty());
}

#[tokio::test(start_paused = true)]
async fn files_from_an_earlier_scope_are_refused_before_anything_is_sent() {
    let rig = answers();
    let other = "01920000-0000-7000-8000-000000001002";
    let second = "01920000-0000-7000-8000-00000000f002";
    let first_chat = rig
        .session
        .new_chat_for_files(files_input(PROJECT))
        .await
        .unwrap();

    uploaded(&rig, &first_chat, FILE);

    let chat = rig
        .session
        .new_chat_for_files(files_input(other))
        .await
        .unwrap();

    uploaded(&rig, &chat, second);

    let both = NewChat::parse(
        Some(other.into()),
        AgentKind::Codex,
        "hi".into(),
        vec![FILE.into(), second.into()],
    )
    .unwrap();
    let creates = rig.creates().len();

    assert!(rig.session.create_chat(both).await.is_err());
    assert_eq!(rig.creates().len(), creates);
    assert!(rig.commands().is_empty());
}

#[tokio::test(start_paused = true)]
async fn two_files_picked_together_share_one_staged_chat() {
    let rig = answers();
    let (first, second) = tokio::join!(
        rig.session.new_chat_for_files(files_input(PROJECT)),
        rig.session.new_chat_for_files(files_input(PROJECT)),
    );
    let (first, second) = (first.unwrap(), second.unwrap());

    assert_eq!(first, second);
    assert!(
        rig.creates()
            .iter()
            .all(|body| body["conversation_id"] == first.as_str())
    );
}

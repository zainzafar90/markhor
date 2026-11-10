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

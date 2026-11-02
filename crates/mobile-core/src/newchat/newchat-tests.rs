use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_demo::title_of;
use crate::newchat::newchat_kit::{accepted, created, down, exhaust, rig, settle};

const PROJECT: &str = "01920000-0000-7000-8000-000000001001";
const FILE: &str = "01920000-0000-7000-8000-00000000f001";

fn input(text: &str) -> NewChat {
    NewChat::parse(
        Some(PROJECT.into()),
        AgentKind::Codex,
        text.into(),
        Vec::new(),
    )
    .unwrap()
}

#[test]
fn a_request_must_carry_text_or_files_and_valid_ids() {
    let parse = |project: Option<&str>, agent, text: &str, files: Vec<String>| {
        NewChat::parse(project.map(Into::into), agent, text.into(), files).err()
    };

    assert!(parse(None, AgentKind::Claude, "  ", vec![]).is_some());
    assert!(parse(Some("nope"), AgentKind::Claude, "hi", vec![]).is_some());
    assert!(parse(None, AgentKind::Acp, "hi", vec![]).is_some());
    assert!(parse(None, AgentKind::Claude, "hi", vec!["bad".into()]).is_some());
    assert!(parse(None, AgentKind::Claude, "", vec![FILE.into()]).is_none());
    assert!(parse(None, AgentKind::Claude, "hi", vec![]).is_none());
}

#[test]
fn a_title_is_the_first_line_cut_to_fit() {
    assert_eq!(title_of("Fix the build\nthen the tests"), "Fix the build");
    assert!(title_of(&"word ".repeat(30)).ends_with('…'));
}

#[test]
fn a_retry_key_never_mixes_two_requests() {
    let with_base = |text: &str, base: &str| NewChat {
        base: Some(base.into()),
        ..input(text)
    };

    assert_ne!(
        with_base("hello", "release|").key("pairing"),
        with_base("|hello", "release").key("pairing")
    );
}

#[tokio::test(start_paused = true)]
async fn the_chat_is_made_first_then_its_first_message_is_sent_once() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let id = rig
        .session
        .create_chat(input("Add dark mode"))
        .await
        .unwrap();

    settle().await;

    let creates = rig.creates();
    let commands = rig.commands();

    assert_eq!(creates.len(), 1);
    assert_eq!(creates[0]["conversation_id"], id.as_str());
    assert_eq!(creates[0]["project_id"], PROJECT);
    assert_eq!(creates[0]["harness"], "codex");
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0]["text"], "Add dark mode");
    assert_eq!(commands[0]["kind"], "queue_next");
    assert!(
        rig.session
            .outbox
            .pending(super::newchat_kit::ORIGIN)
            .unwrap()
            .is_empty()
    );
}

#[tokio::test(start_paused = true)]
async fn a_chat_without_a_project_sends_no_project() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let none = NewChat::parse(None, AgentKind::Claude, "hello".into(), vec![]).unwrap();

    rig.session.create_chat(none).await.unwrap();

    assert!(rig.creates()[0]["project_id"].is_null());
}

#[tokio::test(start_paused = true)]
async fn files_ride_with_the_first_message() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let with_file =
        NewChat::parse(None, AgentKind::Claude, "see".into(), vec![FILE.into()]).unwrap();

    rig.session.create_chat(with_file).await.unwrap();
    settle().await;

    assert_eq!(rig.commands()[0]["attachments"][0], FILE);
}

#[tokio::test(start_paused = true)]
async fn a_failed_creation_sends_nothing_and_the_retry_keeps_its_ids() {
    let rig = rig(
        |request, count| match (request.path.ends_with("/commands"), count) {
            (true, _) => accepted(),
            (false, 1..=8) => down(),
            (false, _) => created(),
        },
    );
    let first = rig.session.create_chat(input("Try again")).await;

    exhaust().await;

    assert!(matches!(first, Err(CoreError::Offline { .. })));
    assert!(rig.commands().is_empty(), "no message without a chat");

    let id = rig.session.create_chat(input("Try again")).await.unwrap();

    settle().await;

    let creates = rig.creates();

    assert_eq!(creates.len(), 9);
    assert!(
        creates
            .iter()
            .all(|each| each["conversation_id"] == id.as_str())
    );
    assert_eq!(rig.commands().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn different_text_after_a_failure_is_a_new_chat() {
    let rig = rig(
        |request, count| match (request.path.ends_with("/commands"), count) {
            (true, _) => accepted(),
            (false, 1..=8) => down(),
            (false, _) => created(),
        },
    );

    let _ = rig.session.create_chat(input("one")).await;
    let second = rig.session.create_chat(input("two")).await.unwrap();

    assert!(
        rig.creates()
            .iter()
            .any(|each| each["conversation_id"] == second.as_str())
    );
    assert_ne!(rig.creates()[0]["conversation_id"], second.as_str());
}

#[tokio::test(start_paused = true)]
async fn an_unpaired_phone_makes_nothing() {
    let rig = rig(|_, _| created());

    rig.session.lock().pairing = None;

    let result = rig.session.create_chat(input("hi")).await;

    assert!(matches!(result, Err(CoreError::Unpaired)));
    assert!(rig.creates().is_empty());
}

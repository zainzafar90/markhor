use markhor_contract::acp_agent::{AcpAgentId, AcpAgentInfo};
use markhor_contract::harness::Harness;

use super::*;
use crate::newchat::newchat_kit::{accepted, created, rig, settle};
use crate::newchat::newchat_unsent::request_of;
use crate::wire::wire_stub::ok;

const MODELS: &str = r#"{"environment_id":"01920000-0000-7000-8000-00000000e001","agents":[
    {"harness":"acp","source":"agent","fetched_at":null,"models":[
        {"id":"fast","label":"Fast","is_default":true,"efforts":null}],"problem":null}]}"#;

fn info(id: &str, label: &str) -> AcpAgentInfo {
    AcpAgentInfo {
        id: AcpAgentId::parse(id).unwrap(),
        label: label.to_owned(),
        capabilities: None,
        status: None,
    }
}

#[test]
fn installed_acp_agents_are_offered_only_when_the_server_runs_the_harness() {
    let agents = [info("devin", "Devin"), info("hermes", "Hermes")];
    let offered = acp_agent_options(&[Harness::Claude, Harness::Acp], &agents);

    assert_eq!(offered.len(), 2);
    assert_eq!(offered[0].id, "devin");
    assert_eq!(offered[0].label, "Devin");
    assert!(acp_agent_options(&[Harness::Claude], &agents).is_empty());
    assert!(acp_agent_options(&[Harness::Acp], &[]).is_empty());
}

#[test]
fn an_acp_chat_needs_a_valid_agent_name_and_text() {
    let parse = |agent: &str, text: &str| NewChat::parse_acp(None, agent, text.into(), vec![]);

    assert!(parse("devin", "hi").is_ok());
    assert!(parse("Bad Name", "hi").is_err());
    assert!(parse("", "hi").is_err());
    assert!(parse("devin", "  ").is_err());
}

#[test]
fn two_agents_never_share_a_retry_key() {
    let key = |agent: &str| {
        NewChat::parse_acp(None, agent, "hello".into(), vec![])
            .unwrap()
            .key("pairing")
    };

    assert_ne!(key("devin"), key("hermes"));
}

#[tokio::test(start_paused = true)]
async fn the_chat_is_created_on_the_chosen_acp_agent() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let input = NewChat::parse_acp(None, "devin", "hello".into(), vec![]).unwrap();

    rig.session.create_chat(input).await.unwrap();
    settle().await;

    let creates = rig.creates();

    assert_eq!(creates[0]["harness"], "acp");
    assert_eq!(creates[0]["acp_agent"], "devin");
}

#[tokio::test(start_paused = true)]
async fn the_models_come_from_the_named_agent() {
    let rig = rig(|_, _| ok(MODELS));
    let shown = rig
        .session
        .new_chat_acp_models("devin".to_owned())
        .await
        .unwrap();
    let seen = rig.seen.lock().unwrap();

    assert_eq!(shown.models.len(), 1);
    assert!(
        seen.iter()
            .any(|request| request.path.contains("acp_agent=devin"))
    );
}

#[test]
fn a_saved_acp_chat_keeps_its_agent_when_it_is_made_again() {
    let first = NewChat::parse_acp(None, "devin", "hello".into(), vec![]).unwrap();
    let chat = markhor_contract::ids::ConversationId::new_v7();
    let record = crate::cache::cache_outbox::StoredSend::new(
        "https://phone.test".into(),
        "pairing".into(),
        chat.to_string(),
        markhor_contract::command::SubmitCommand {
            command_id: markhor_contract::ids::CommandId::new_v7(),
            kind: markhor_contract::command::CommandKind::QueueNext,
            text: "hello".into(),
            settings: markhor_contract::command::CommandSettings { model: None },
            expected_run_id: None,
            expected_environment_id: None,
            attachments: Vec::new(),
            images_as_files: false,
            skip_idle_compaction: false,
            retry_of: None,
        },
        Vec::new(),
    )
    .with_create(first.body(chat));
    let again = request_of(&record).unwrap();

    assert_eq!(again.harness, Harness::Acp);
    assert_eq!(again.acp_agent, first.acp_agent);
}

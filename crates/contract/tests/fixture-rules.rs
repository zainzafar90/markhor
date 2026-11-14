#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::SubmitCommand;
use markhor_contract::conversation_marks::MarkChange;
use markhor_contract::event::{CreatedFacts, Event, EventEnvelope};
use markhor_contract::write::{CreateConversation, RenameConversation};
use serde_json::Value;

fn read_fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("{name}.json"));

    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn submit_rejects_unknown_fields() {
    let mut body = read_fixture("command-submit-queue-next");
    body["settings_override"] = Value::Bool(true);

    assert!(serde_json::from_value::<SubmitCommand>(body).is_err());
}

#[test]
fn create_without_harness_field_means_server_default() {
    let mut body = read_fixture("conversation-create");
    body.as_object_mut().unwrap().remove("harness");

    let parsed: CreateConversation = serde_json::from_value(body).unwrap();

    assert_eq!(parsed.harness, None);
}

#[test]
fn subagents_absent_means_default_and_unknown_is_rejected() {
    let mut body = read_fixture("conversation-create-with-harness");
    body.as_object_mut().unwrap().remove("subagents");

    let parsed: CreateConversation = serde_json::from_value(body.clone()).unwrap();

    assert_eq!(parsed.subagents, None);

    body["subagents"] = Value::String("auto".to_owned());

    assert!(serde_json::from_value::<CreateConversation>(body).is_err());
}

#[test]
fn unknown_harness_is_rejected() {
    let mut body = read_fixture("conversation-create-with-harness");
    body["harness"] = Value::String("pi".to_owned());

    assert!(serde_json::from_value::<CreateConversation>(body.clone()).is_ok());

    body["harness"] = Value::String("cursor".to_owned());

    assert!(serde_json::from_value::<CreateConversation>(body.clone()).is_ok());

    body["harness"] = Value::String("gpt".to_owned());

    assert!(serde_json::from_value::<CreateConversation>(body).is_err());
}

#[test]
fn rename_rejects_unknown_fields_and_sources() {
    let mut body = read_fixture("conversation-rename");
    body["source"] = Value::String("user".to_owned());

    assert!(serde_json::from_value::<RenameConversation>(body).is_err());

    let mut event = read_fixture("event-conversation-titled");
    event["data"]["source"] = Value::String("agent".to_owned());

    assert!(serde_json::from_value::<EventEnvelope>(event).is_err());
}

#[test]
fn mark_changes_reject_unknown_marks_and_fields() {
    let mut body = read_fixture("conversation-mark-seen");

    assert!(serde_json::from_value::<MarkChange>(body.clone()).is_ok());

    body["pinned"] = Value::Bool(true);

    assert!(serde_json::from_value::<MarkChange>(body).is_err());
    assert!(serde_json::from_value::<MarkChange>(serde_json::json!({ "mark": "unread" })).is_err());
}

#[test]
fn created_events_journaled_before_projects_still_parse() {
    let mut event = read_fixture("event-conversation-created");
    event["data"].as_object_mut().unwrap().remove("project_id");

    let parsed: EventEnvelope = serde_json::from_value(event).unwrap();

    assert!(matches!(
        parsed.event,
        Event::ConversationCreated(CreatedFacts {
            project_id: None,
            ..
        })
    ));
}

#[test]
fn created_events_journaled_before_acp_still_parse_with_no_agent() {
    let parsed: EventEnvelope =
        serde_json::from_value(read_fixture("event-conversation-created")).unwrap();

    assert!(matches!(
        parsed.event,
        Event::ConversationCreated(CreatedFacts {
            acp_agent: None,
            ..
        })
    ));
}

#[test]
fn a_created_event_for_an_acp_chat_carries_its_agent_and_round_trips() {
    let mut event = read_fixture("event-conversation-created");

    event["data"]["harness"] = Value::String("acp".to_owned());
    event["data"]["acp_agent"] = Value::String("hermes".to_owned());

    let parsed: EventEnvelope = serde_json::from_value(event.clone()).unwrap();

    assert_eq!(serde_json::to_value(&parsed).unwrap(), event);
}

#[test]
fn an_acp_agent_id_that_could_reach_a_path_is_refused_at_the_boundary() {
    for bad in ["../hermes", "Hermes", "-x", "", "a b"] {
        let mut body = read_fixture("conversation-create-acp");
        body["acp_agent"] = Value::String(bad.to_owned());

        assert!(
            serde_json::from_value::<CreateConversation>(body).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn attachment_ids_join_the_fingerprint_and_text_only_keeps_v1() {
    let vector = read_fixture("fingerprint-vector-attachments");
    let mut body: SubmitCommand =
        serde_json::from_value(read_fixture("command-submit-attachments")).unwrap();
    let conversation = serde_json::from_value(vector["conversation_id"].clone()).unwrap();

    assert_eq!(
        body.fingerprint(conversation),
        vector["fingerprint"].as_str().unwrap()
    );

    body.attachments.clear();

    let v1 = markhor_contract::command::fingerprint(conversation, body.kind, "", None, None);

    assert_eq!(body.fingerprint(conversation), v1);
}

#[test]
fn a_run_end_without_an_account_or_times_means_default_and_unknown() {
    let mut event = read_fixture("event-run-ended");

    event["data"].as_object_mut().unwrap().remove("account");

    let parsed: EventEnvelope = serde_json::from_value(event).unwrap();

    assert!(matches!(
        parsed.event,
        Event::RunEnded { account: None, .. }
    ));

    let mut block = read_fixture("block-run-status-account");

    for key in ["account", "started_at", "ended_at"] {
        block.as_object_mut().unwrap().remove(key);
    }

    let parsed: Block = serde_json::from_value(block).unwrap();

    assert!(matches!(
        parsed.kind,
        BlockKind::RunStatus {
            account: None,
            started_at: None,
            ended_at: None,
            ..
        }
    ));
}

#[test]
fn a_tool_block_without_images_reads_as_none_and_writes_none_back() {
    let mut block = read_fixture("block-tool-images");

    block.as_object_mut().unwrap().remove("images");

    let parsed: Block = serde_json::from_value(block.clone()).unwrap();

    assert!(matches!(&parsed.kind, BlockKind::Tool { images, .. } if images.is_empty()));
    assert_eq!(serde_json::to_value(&parsed).unwrap(), block);
}

#[test]
fn a_tool_result_event_without_images_reads_as_none() {
    let mut event = read_fixture("tool-result-images-envelope");

    event["data"].as_object_mut().unwrap().remove("images");

    let parsed: EventEnvelope = serde_json::from_value(event).unwrap();

    assert!(matches!(&parsed.event, Event::RunToolResult(result) if result.images.is_empty()));
}

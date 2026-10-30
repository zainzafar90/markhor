#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::approval::{ask, decide, wait_approval};
use support::fixture::{copy_from, fixture};
use support::flow::{journal, send, wait_status};
use support::server::TestServer;

const FIXTURE_CONVERSATION: &str = "01920000-0000-7000-8000-00000000c001";
const FIXTURE_COMMAND: &str = "01920000-0000-7000-8000-00000000a001";
const FIXTURE_RUN: &str = "01920000-0000-7000-8000-00000000b001";
const FIXTURE_APPROVAL: &str = "01920000-0000-7000-8000-00000000d001";

fn as_fixture(value: &Value, run_id: &str, approval_id: &str) -> Value {
    let text = value
        .to_string()
        .replace(run_id, FIXTURE_RUN)
        .replace(approval_id, FIXTURE_APPROVAL);

    serde_json::from_str(&text).unwrap()
}

#[tokio::test]
async fn approval_block_and_events_match_golden_fixtures() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let done = Script::new().completed();

    adapter.push_script(
        Script::new()
            .session()
            .approval(ask("a1"), done.clone(), done),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation: ConversationId = serde_json::from_value(json!(FIXTURE_CONVERSATION)).unwrap();
    let command: CommandId = serde_json::from_value(json!(FIXTURE_COMMAND)).unwrap();

    client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": conversation }),
        )
        .await;
    assert_eq!(
        send(&client, conversation, command, "ask").await.status,
        201
    );

    let approval = wait_approval(&client, conversation).await;
    let approval_id = approval.to_string();
    let run_id = adapter.starts()[0].run_id.to_string();
    let page = client
        .get(&format!("/v1/conversations/{conversation}/blocks"))
        .await
        .value();
    let pending = page["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|block| block["kind"] == "approval")
        .unwrap();
    let pending = as_fixture(pending, &run_id, &approval_id);
    let mut expected = fixture("block-approval");

    copy_from(&mut expected, &pending, &["/ordinal"]);
    assert_eq!(pending, expected);

    let reply = decide(&client, approval, "allow").await;
    let mut expected_reply = fixture("reply-approval");

    copy_from(&mut expected_reply, &reply.value(), &["/environment_id"]);
    assert_eq!(
        as_fixture(&reply.value(), &run_id, &approval_id),
        expected_reply
    );
    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let events = journal(&client).await;

    for name in ["run-approval-requested", "run-approval-resolved"] {
        let golden = fixture(&format!("event-{name}"));
        let emitted = events
            .iter()
            .map(|event| as_fixture(&serde_json::to_value(event).unwrap(), &run_id, &approval_id))
            .find(|event| event["type"] == golden["type"])
            .unwrap_or_else(|| panic!("no {name} event emitted"));

        assert_eq!(emitted["data"], golden["data"], "{name} data");
        assert_eq!(emitted["run_id"], golden["run_id"], "{name} run_id");
        assert_eq!(
            emitted["command_id"], golden["command_id"],
            "{name} command_id"
        );
    }

    let late = decide(&client, approval, "deny").await;
    let mut expected_error = fixture("reply-error-approval-resolved");

    copy_from(&mut expected_error, &late.value(), &["/environment_id"]);
    expected_error["message"] = json!("approval was already allowed");
    assert_eq!(late.value(), expected_error);
}

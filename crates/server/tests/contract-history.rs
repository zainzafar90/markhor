#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter, Script, Step, sample_questions};
use zenro_contract::adapter::AdapterEvent;
use zenro_contract::block::BlockPage;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{CommandId, ConversationId};
use zenro_contract::usage::Usage;

use support::bookmark::bookmark;
use support::fixture::{fixture, fixtures_dir, sorted_keys};
use support::flow::{journal, mark, page, send, set_subagents, wait_status};
use support::recovery::crash_and_reconcile;
use support::server::TestServer;

const FIXTURE_CONVERSATION: &str = "01920000-0000-7000-8000-00000000c001";
const FIXTURE_COMMAND: &str = "01920000-0000-7000-8000-00000000a001";
const FIXTURE_RUN: &str = "01920000-0000-7000-8000-00000000b001";

fn golden_turn() -> Script {
    Script::new()
        .session()
        .reasoning("Greeting.")
        .text("Hi")
        .tool_call("t1", "Read", "{\"file_path\":\"README.md\"}")
        .tool_result("t1", false, "# Zenro")
        .step(Step::Emit(AdapterEvent::Usage(golden_usage())))
        .completed()
}

fn golden_usage() -> Usage {
    serde_json::from_value(fixture("event-run-usage")["data"].clone()).unwrap()
}

fn with_fixture_run(value: &Value, run_id: &str) -> Value {
    serde_json::from_str(&value.to_string().replace(run_id, FIXTURE_RUN)).unwrap()
}

#[tokio::test]
async fn block_page_and_run_events_match_golden_fixtures() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(golden_turn());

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
        send(&client, conversation, command, "Say hi in one word.")
            .await
            .status,
        201
    );
    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let run_id = adapter.starts()[0].run_id.to_string();
    let target = format!("cmd:{command}");

    assert_eq!(bookmark(&client, conversation, &target, true).await.0, 200);

    let reply = client
        .get(&format!("/v1/conversations/{conversation}/blocks"))
        .await;
    let mut page_value = with_fixture_run(&reply.value(), &run_id);
    let expected = fixture("block-page");

    reply.json::<BlockPage>();
    page_value["environment_id"] = expected["environment_id"].clone();

    /* the bookmark event is one past the run's last event */
    assert_eq!(
        page_value["seq"],
        json!(expected["seq"].as_u64().unwrap() + 1)
    );
    page_value["seq"] = expected["seq"].clone();

    /* the send time is the server's clock; the fixture pins it */
    for block in page_value["blocks"].as_array_mut().unwrap() {
        if block["kind"] == "user_text" {
            block["sent_at"] = json!("2026-10-24T03:00:00Z");
        }
    }

    assert_eq!(page_value, expected);

    let events = journal(&client).await;

    for name in [
        "run-text",
        "run-reasoning",
        "run-tool-call",
        "run-tool-result",
        "run-usage",
        "run-ended",
    ] {
        let golden = fixture(&format!("event-{name}"));
        let emitted = events
            .iter()
            .map(|event| with_fixture_run(&serde_json::to_value(event).unwrap(), &run_id))
            .find(|event| event["type"] == golden["type"])
            .unwrap_or_else(|| panic!("no {name} event emitted"));

        assert_eq!(emitted["data"], golden["data"], "{name} data");
        assert_eq!(emitted["run_id"], golden["run_id"], "{name} run_id");
        assert_eq!(
            emitted["command_id"], golden["command_id"],
            "{name} command_id"
        );
    }
}

#[tokio::test]
async fn every_event_fixture_type_is_emitted_with_the_same_shape() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(golden_turn());
    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));
    adapter.push_script(
        Script::new()
            .session()
            .approval_unanswered(["a1", "Bash", "touch zenro-approval-test"])
            .question_unanswered("n1", sample_questions())
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = support::flow::create_conversation(&client).await;
    let first = support::flow::send_new(&client, conversation, "one").await;

    wait_status(&client, conversation, first, CommandStatus::Completed).await;

    let second = support::flow::send_new(&client, conversation, "two").await;

    wait_status(
        &client,
        conversation,
        second,
        CommandStatus::DispatchUnknown,
    )
    .await;

    let resolve = json!({ "action": "mark_done" });
    let resolve = client
        .post(&format!("/v1/commands/{second}/resolve"), &resolve)
        .await;

    assert_eq!(resolve.status, 200, "{}", resolve.body);

    let third = support::flow::send_new(&client, conversation, "three").await;

    wait_status(&client, conversation, third, CommandStatus::Completed).await;
    assert!(page(&client, conversation).await.blocks.len() >= 6);
    support::workspace_flow::workspace_flow(&client, &support::workspace::home(&server)).await;
    assert_eq!(
        set_subagents(&client, conversation, "off").await.status,
        200
    );

    let target = format!("cmd:{first}");

    assert_eq!(bookmark(&client, conversation, &target, true).await.0, 200);

    let snooze = json!({ "mark": "snooze", "until": null });

    assert_eq!(mark(&client, conversation, snooze).await.status, 200);
    support::usage_flow::usage_flow(&client, &adapter).await;
    support::controls_flow::controls_flow(&client, &adapter).await;
    support::steer::steer_flow(&client, &adapter).await;
    adapter.track_native_turns();
    support::rewind::rewind_flow(&client).await;
    support::import::import_flow(&client, &adapter, &support::workspace::home(&server)).await;

    let server = crash_and_reconcile(server, adapter, conversation, "not_started").await;
    let client = server.client();

    let events: Vec<Value> = journal(&client)
        .await
        .iter()
        .map(|event| serde_json::to_value(event).unwrap())
        .collect();
    let fixtures = std::fs::read_dir(fixtures_dir()).unwrap();

    for entry in fixtures {
        let name = entry.unwrap().file_name().into_string().unwrap();

        let Some(name) = name
            .strip_prefix("event-")
            .and_then(|n| n.strip_suffix(".json"))
        else {
            continue;
        };

        let golden = fixture(&format!("event-{name}"));

        let emitted = events
            .iter()
            .find(|event| event["type"] == golden["type"])
            .unwrap_or_else(|| panic!("server never emitted {}", golden["type"]));

        assert_eq!(
            sorted_keys(emitted),
            sorted_keys(&golden),
            "{name} envelope keys"
        );
        assert_eq!(
            sorted_keys(&emitted["data"]),
            sorted_keys(&golden["data"]),
            "{name} data keys"
        );
    }
}

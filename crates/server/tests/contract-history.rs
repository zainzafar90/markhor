#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step, sample_questions};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use markhor_contract::block::BlockPage;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::bookmark::bookmark;
use support::fixture::{fixture, fixtures_dir, sorted_keys};
use support::flow::{journal, mark, page, send, set_subagents, wait_status};
use support::golden_turn::{FIXTURE_COMMAND, FIXTURE_CONVERSATION, golden_turn, with_fixture_run};
use support::recovery::crash_and_reconcile;
use support::server::TestServer;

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

    /* bookmark event is one past run's last event */
    assert_eq!(
        page_value["seq"],
        json!(expected["seq"].as_u64().unwrap() + 1)
    );
    page_value["seq"] = expected["seq"].clone();

    /* chat-open list has its own fixture */
    let todos = page_value.as_object_mut().unwrap().remove("todos").unwrap();

    assert_eq!(todos["items"], json!([]));
    assert_eq!(todos["conversation_id"], json!(conversation));

    /* send time is the server's clock; fixture pins */
    for block in page_value["blocks"].as_array_mut().unwrap() {
        if block["kind"] == "user_text" {
            block["sent_at"] = json!("2026-10-24T03:00:00Z");
        }

        /* run times are the server's clock too */
        if let Some(run) = block.as_object_mut().filter(|b| b["kind"] == "run_status") {
            run.remove("started_at");
            run.remove("ended_at");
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
            .commands(vec![AgentCommand {
                name: "review".to_owned(),
                description: None,
                kind: AgentCommandKind::Command,
            }])
            .approval_unanswered(["a1", "Bash", "touch markhor-approval-test"])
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

    let target = support::schedule::chat_target(conversation);
    let mut task =
        support::schedule::every_body("01920000-0000-7000-8000-00000000d0e1", target, 60);

    task["enabled"] = json!(false);
    assert!(support::schedule::create_task(&client, &task).await.status < 300);
    support::usage_flow::usage_flow(&client, &adapter).await;
    support::controls_flow::controls_flow(&client, &adapter).await;
    support::steer::steer_flow(&client, &adapter).await;
    support::rewind::rewind_flow(&client, &adapter).await;
    support::handoff::handoff_flow(&client).await;
    support::import::import_flow(&client, &adapter, &support::workspace::home(&server)).await;
    support::file_save::save_flow(&client, &support::workspace::home(&server)).await;
    support::mcp_flow::mcp_flow(&client, &adapter, &support::workspace::home(&server)).await;
    support::transfer_flow::transfer_flow(&client, &server, dir.path()).await;

    let server = crash_and_reconcile(server, adapter, conversation, "not_started").await;
    let client = server.client();

    let mut events = support::pull_requests::journal_with_pr_events(&client).await;

    /* only boot repair emits it */
    events.extend(support::rewind_boot::interrupted_rewind_journal().await);
    events.extend(support::accounts_changed::accounts_changed_journal().await);
    events.extend(support::burst::legacy_parked_tool_journal().await);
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

        let same_type: Vec<&Value> = events
            .iter()
            .filter(|event| event["type"] == golden["type"])
            .collect();

        assert!(
            !same_type.is_empty(),
            "server never emitted {}",
            golden["type"]
        );
        assert!(
            same_type.iter().any(|emitted| same_shape(emitted, &golden)),
            "{name}: no emitted {} has its keys; emitted {:?}",
            golden["type"],
            same_type
                .iter()
                .map(|emitted| sorted_keys(&emitted["data"]))
                .collect::<Vec<_>>()
        );
    }
}

/* keys the contract itself accepts as absent */
fn optional_data_keys(golden: &Value) -> Vec<String> {
    sorted_keys(&golden["data"])
        .into_iter()
        .filter(|key| {
            let mut trimmed = golden.clone();

            trimmed["data"].as_object_mut().unwrap().remove(key);
            serde_json::from_value::<EventEnvelope>(trimmed).is_ok()
        })
        .collect()
}

/* equal keys, or only contract-optional ones missing */
fn same_shape(emitted: &Value, golden: &Value) -> bool {
    let (have, want) = (sorted_keys(&emitted["data"]), sorted_keys(&golden["data"]));
    let optional = optional_data_keys(golden);

    sorted_keys(emitted) == sorted_keys(golden)
        && have.iter().all(|key| want.contains(key))
        && want
            .iter()
            .all(|key| have.contains(key) || optional.contains(key))
}

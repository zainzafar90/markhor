#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{create_conversation, journal, of_type, send_new, wait_status};
use support::server::TestServer;

async fn run(client: &Client, adapter: &Arc<FakeAdapter>, chat: ConversationId, script: Script) {
    adapter.push_script(script.completed());

    let command = send_new(client, chat, "work").await;

    wait_status(client, chat, command, CommandStatus::Completed).await;
}

fn todo_write(id: &str, todos: &Value) -> Script {
    let input = json!({ "todos": todos }).to_string();

    Script::new()
        .session()
        .tool_call(id, "TodoWrite", &input)
        .tool_result(id, false, "ok")
}

async fn todos(client: &Client, chat: ConversationId) -> Value {
    client
        .get(&format!("/v1/conversations/{chat}/todos"))
        .await
        .value()
}

fn texts(list: &Value) -> Vec<(String, String)> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let text = item["text"].as_str().unwrap().to_owned();

            (text, item["status"].as_str().unwrap().to_owned())
        })
        .collect()
}

fn pair(text: &str, status: &str) -> (String, String) {
    (text.to_owned(), status.to_owned())
}

#[tokio::test]
async fn a_newer_snapshot_replaces_the_list_and_an_empty_one_clears_it() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = json!([{ "content": "Read", "status": "in_progress", "activeForm": "Reading" }]);

    let second = json!([
        { "content": "Read", "status": "completed" },
        { "content": "Fix", "status": "in_progress" },
    ]);

    run(&client, &adapter, chat, todo_write("t1", &first)).await;
    run(&client, &adapter, chat, todo_write("t2", &second)).await;

    assert_eq!(
        texts(&todos(&client, chat).await),
        [pair("Read", "completed"), pair("Fix", "in_progress")]
    );

    run(&client, &adapter, chat, todo_write("t3", &json!([]))).await;

    assert_eq!(texts(&todos(&client, chat).await), []);
    assert_eq!(of_type(&journal(&client).await, "run.todos").len(), 3);
}

fn plan(explanation: Option<&str>, status: &str) -> Script {
    let steps = json!([{ "step": "Parse", "status": status }]);
    let input = json!({ "explanation": explanation, "plan": steps });

    Script::new()
        .session()
        .tool_call("p1", "update_plan", &input.to_string())
}

#[tokio::test]
async fn a_plan_explanation_follows_the_list_it_came_with() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    run(
        &client,
        &adapter,
        chat,
        plan(Some("Parser first"), "pending"),
    )
    .await;
    assert_eq!(todos(&client, chat).await["explanation"], "Parser first");

    run(
        &client,
        &adapter,
        chat,
        plan(Some("Parser done"), "pending"),
    )
    .await;
    assert_eq!(todos(&client, chat).await["explanation"], "Parser done");

    run(&client, &adapter, chat, plan(None, "completed")).await;
    assert_eq!(todos(&client, chat).await["explanation"], Value::Null);
    assert_eq!(of_type(&journal(&client).await, "run.todos").len(), 3);
}

#[tokio::test]
async fn an_input_past_the_preview_still_gives_the_full_list() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    let items: Vec<Value> = (0..100)
        .map(|index| json!({ "content": format!("Step {index} {}", "x".repeat(80)), "status": "pending" }))
        .collect();

    run(&client, &adapter, chat, todo_write("t1", &json!(items))).await;

    assert_eq!(texts(&todos(&client, chat).await).len(), 100);
}

#[tokio::test]
async fn codex_plans_opencode_todos_and_claude_tasks_all_land_in_one_list() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let plan = json!({ "explanation": null, "plan": [{ "step": "Plan", "status": "inProgress" }] });
    let open = json!({ "todos": [{ "content": "Old", "status": "cancelled", "priority": "low", "id": "a" }] });

    let codex = Script::new()
        .session()
        .tool_call("p1", "update_plan", &plan.to_string());

    let opencode = Script::new()
        .session()
        .tool_call("o1", "todowrite", &open.to_string());

    let tasks = Script::new()
        .session()
        .tool_call("c1", "TaskCreate", r#"{"subject":"Ship it"}"#)
        .tool_result("c1", false, "Task #1 created successfully: Ship it")
        .tool_call(
            "u1",
            "TaskUpdate",
            r#"{"taskId":"1","status":"in_progress"}"#,
        )
        .tool_result("u1", false, "Updated task #1 status");

    run(&client, &adapter, chat, codex).await;

    assert_eq!(
        texts(&todos(&client, chat).await),
        [pair("Plan", "in_progress")]
    );

    run(&client, &adapter, chat, opencode).await;
    assert_eq!(texts(&todos(&client, chat).await), [pair("Old", "pending")]);

    run(&client, &adapter, chat, todo_write("t0", &json!([]))).await;
    run(&client, &adapter, chat, tasks).await;

    assert_eq!(
        texts(&todos(&client, chat).await),
        [pair("Ship it", "in_progress")]
    );
}

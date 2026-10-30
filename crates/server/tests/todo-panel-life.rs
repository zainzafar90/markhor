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
async fn the_list_outlives_the_turn_a_restart_and_a_second_device() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let open = json!([{ "content": "Unfinished", "status": "in_progress" }]);

    run(&client, &adapter, chat, todo_write("t1", &open)).await;
    run(
        &client,
        &adapter,
        chat,
        Script::new().session().text("no list here"),
    )
    .await;

    let before = todos(&client, chat).await;

    server.stop();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let after = todos(&server.client(), chat).await;

    assert_eq!(texts(&before), [pair("Unfinished", "in_progress")]);
    assert_eq!(after, before);
    assert!(after["seq"].as_u64().unwrap() > 0);
}

#[tokio::test]
async fn a_repeated_or_broken_snapshot_journals_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let list = json!([{ "content": "Same", "status": "pending" }]);
    let broken = Script::new()
        .session()
        .tool_call("b1", "TodoWrite", r#"{"todos":[{"con"#);

    run(&client, &adapter, chat, todo_write("t1", &list)).await;
    run(&client, &adapter, chat, todo_write("t2", &list)).await;
    run(&client, &adapter, chat, broken).await;

    assert_eq!(of_type(&journal(&client).await, "run.todos").len(), 1);
    assert_eq!(
        texts(&todos(&client, chat).await),
        [pair("Same", "pending")]
    );
}

#[tokio::test]
async fn an_unknown_chat_has_no_list() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let fresh = create_conversation(&client).await;
    let missing = client
        .get(&format!(
            "/v1/conversations/{}/todos",
            ConversationId::new_v7()
        ))
        .await;

    assert_eq!(todos(&client, fresh).await["seq"], 0);
    assert_eq!(missing.status, 404);
}

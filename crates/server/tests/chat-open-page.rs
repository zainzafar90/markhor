#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{create_conversation, send_new, wait_status};
use support::import::{SESSION, fake_session, import, project_at};
use support::server::TestServer;
use support::workspace::home;

async fn blocks(client: &Client, chat: ConversationId, query: &str) -> Value {
    client
        .get(&format!("/v1/conversations/{chat}/blocks{query}"))
        .await
        .value()
}

#[tokio::test]
async fn the_newest_page_carries_the_todo_list_the_todos_route_returns() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let input = json!({ "todos": [{ "content": "Read", "status": "in_progress" }] });

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "TodoWrite", &input.to_string())
            .tool_result("t1", false, "ok")
            .completed(),
    );

    let command = send_new(&client, chat, "work").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let route = client
        .get(&format!("/v1/conversations/{chat}/todos"))
        .await
        .value();
    let page = blocks(&client, chat, "").await;

    assert_eq!(page["todos"], route);
    assert_eq!(page["todos"]["items"][0]["text"], "Read");
    assert!(page.get("import").is_none(), "born in Markhor");
}

#[tokio::test]
async fn an_empty_chat_still_marks_its_page_with_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let page = blocks(&client, chat, "").await;

    assert_eq!(page["todos"]["items"], json!([]));
    assert_eq!(page["todos"]["seq"], 0);
}

#[tokio::test]
async fn an_imported_chat_page_carries_the_import_status_and_older_pages_carry_neither() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = ConversationId::new_v7();

    adapter
        .sessions
        .add(fake_session(&repo, SESSION, 1_000, 500));
    import(&client, project, "fake", SESSION, chat).await;

    let route = client
        .get(&format!("/v1/conversations/{chat}/import"))
        .await
        .value();
    let newest = blocks(&client, chat, "").await;
    let older = blocks(&client, chat, "?before=50").await;

    assert_eq!(newest["import"], route["import"]);
    assert_eq!(newest["import"]["skipped"], 299);
    assert!(older.get("import").is_none() && older.get("todos").is_none());
}

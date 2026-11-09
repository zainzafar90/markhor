#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};

use support::flow::{create_conversation, wait_status};
use support::schedule::{
    chat_target, create_task, every_body, move_clock, new_chat_target, runs, task, wait_runs,
    wait_state,
};
use support::server::TestServer;
use support::workspace::{home, make_repo, open_project};

const TASK: &str = "01920000-0000-7000-8000-00000000d001";
const STEP: i64 = 15 * 60;

#[tokio::test]
async fn an_every_task_queues_an_ordinary_command_into_its_chat_when_due() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let created = create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    assert_eq!(created.status, 201, "{}", created.body);
    assert!(runs(&client, TASK).await.is_empty());

    move_clock(&barriers, STEP + 1);

    let run = wait_state(&client, TASK, "done").await;
    let command: CommandId = serde_json::from_value(run["command_id"].clone()).unwrap();

    assert_eq!(run["conversation_id"], chat.to_string());
    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(adapter.starts().len(), 1);
}

#[tokio::test]
async fn a_run_stays_running_until_its_turn_ends() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();

    barriers.arm(Point::MidStream);
    adapter.push_script(
        Script::new()
            .session()
            .text("working")
            .barrier(Point::MidStream)
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);
    support::control::reached(&barriers, Point::MidStream).await;

    let running = wait_state(&client, TASK, "running").await;

    assert!(running["ended_at"].is_null());

    barriers.release(Point::MidStream);

    let done = wait_state(&client, TASK, "done").await;

    assert!(done["ended_at"].is_string());
}

#[tokio::test]
async fn a_failed_turn_marks_the_run_failed_not_done() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);

    let run = wait_state(&client, TASK, "failed").await;

    assert_eq!(run["reason"], "turn failed");
}

#[tokio::test]
async fn a_new_chat_task_makes_a_chat_named_after_it_and_sends_into_that() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let project = open_project(&client, &make_repo(&home(&server).join("site"))).await;
    let body = every_body(TASK, new_chat_target(&project.to_string()), 15);

    assert_eq!(create_task(&client, &body).await.status, 201);
    move_clock(&barriers, STEP + 1);

    let run = wait_state(&client, TASK, "done").await;
    let chat: ConversationId = serde_json::from_value(run["conversation_id"].clone()).unwrap();
    let listed: serde_json::Value = client.get("/v1/conversations").await.value();
    let titled = listed["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["conversation_id"] == chat.to_string())
        .unwrap();

    assert_eq!(titled["title"], "Check CI");
    assert_eq!(titled["project_id"], project.to_string());
}

#[tokio::test]
async fn run_now_sends_the_prompt_once_and_reports_done_after_the_turn() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let path = format!("/v1/schedule/tasks/{TASK}/run-now");
    let operation = serde_json::json!({ "operation_id": uuid::Uuid::now_v7() });
    let first = client.post(&path, &operation).await;

    assert_eq!(first.status, 201, "{}", first.body);

    wait_runs(&client, TASK, 1).await;
    wait_state(&client, TASK, "done").await;
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;

    let retry = client.post(&path, &operation).await;

    assert_eq!(retry.status, 200, "{}", retry.body);
    assert_eq!(
        retry.value()["run"]["run_id"],
        first.value()["run"]["run_id"]
    );
    assert_eq!(
        adapter.starts().len(),
        1,
        "a retry after the run ended resent"
    );
    assert!(task(&client, TASK).await["last_run"]["state"] == "done");
    assert!(task(&client, TASK).await["moved_on_seq"].is_null());
}

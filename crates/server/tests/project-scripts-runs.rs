#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{ConversationId, ScriptRunId};
use markhor_contract::project_script::{ScriptRunReply, ScriptRunStatus, ScriptTrigger};
use serde_json::json;

use support::client::Client;
use support::script_flow::{ended, printed, script, set_scripts, start};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, new_chat, open_project};

async fn chat_with(client: &Client, server: &TestServer) -> ConversationId {
    let project = open_project(client, &make_repo(&home(server).join("site"))).await;
    let scripts = json!([
        script("test", "echo testing; exit 0", 30),
        script("slow", "sleep 30", 1),
        script("dev", "echo up; sleep 30", 60),
    ]);

    assert_eq!(set_scripts(client, project, scripts).await.status, 200);

    let (chat, reply) = new_chat(client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    chat
}

#[tokio::test]
async fn a_manual_run_succeeds_and_a_retry_with_its_id_replays() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = chat_with(&client, &server).await;
    let run_id = ScriptRunId::new_v7();
    let first = start(&client, chat, run_id, "test").await;

    assert_eq!(first.status, 201, "{}", first.body);
    assert_eq!(
        first.json::<ScriptRunReply>().run.trigger,
        ScriptTrigger::Manual
    );

    let run = ended(&client, chat, "test").await;
    let again = start(&client, chat, run_id, "test").await;
    let other = start(&client, chat, run_id, "dev").await;

    assert_eq!(
        (run.status, run.output.as_str()),
        (ScriptRunStatus::Succeeded, "testing\n")
    );
    assert_eq!(again.status, 200);
    assert!(again.json::<ScriptRunReply>().replayed);
    assert_eq!(
        other.status, 409,
        "a reused id must not start another script"
    );
}

#[tokio::test]
async fn a_run_past_its_timeout_is_killed_and_marked_timed_out() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = chat_with(&client, &server).await;
    let began = Instant::now();

    start(&client, chat, ScriptRunId::new_v7(), "slow").await;

    let run = ended(&client, chat, "slow").await;

    assert_eq!(
        (run.status, run.exit_code),
        (ScriptRunStatus::TimedOut, None)
    );
    assert!(
        began.elapsed() < Duration::from_secs(10),
        "the timeout did not kill it"
    );
}

#[tokio::test]
async fn a_running_script_stops_on_request_and_cannot_run_twice_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = chat_with(&client, &server).await;
    let run_id = ScriptRunId::new_v7();

    start(&client, chat, run_id, "dev").await;

    let twice = start(&client, chat, ScriptRunId::new_v7(), "dev").await;

    printed(&client, chat, "dev", "up").await;

    let stop = client
        .post(&format!("/v1/script-runs/{run_id}/stop"), &json!({}))
        .await;
    let run = ended(&client, chat, "dev").await;

    assert_eq!(
        (twice.status, error_code(&twice).as_str()),
        (409, "run_active")
    );
    assert_eq!(stop.status, 200, "{}", stop.body);
    assert_eq!(run.status, ScriptRunStatus::Stopped);
    assert_eq!(run.output, "up\n");
}

#[tokio::test]
async fn unknown_scripts_and_projectless_chats_are_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = chat_with(&client, &server).await;
    let loose = support::flow::create_conversation(&client).await;
    let missing = start(&client, chat, ScriptRunId::new_v7(), "deploy").await;
    let projectless = start(&client, loose, ScriptRunId::new_v7(), "test").await;

    assert_eq!(missing.status, 404);
    assert_eq!(projectless.status, 404);
}

#[tokio::test]
async fn a_run_left_running_by_a_crash_reads_unknown_after_boot() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = chat_with(&client, &server).await;

    start(&client, chat, ScriptRunId::new_v7(), "dev").await;
    tokio::time::sleep(Duration::from_millis(700)).await;
    server.crash();

    let server = TestServer::start(dir.path(), adapter);
    let run = ended(&server.client(), chat, "dev").await;

    assert_eq!(run.status, ScriptRunStatus::Unknown);
    assert!(run.ended_at.is_some());
}

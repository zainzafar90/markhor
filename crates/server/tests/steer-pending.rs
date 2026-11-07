#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, sample_questions};
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::CommandId;
use markhor_contract::question::QuestionStatus;
use serde_json::json;

use support::approval::{approval_status, ask, wait_approval};
use support::flow::{create_conversation, send_new};
use support::question::{question_status, wait_question};
use support::server::TestServer;
use support::steer::{started_run, steer};

#[tokio::test]
async fn accepted_steer_declines_the_pending_approval() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().approval(
        ask("permission"),
        Script::new().completed(),
        Script::new().hang(),
    ));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "need permission").await;
    wait_approval(&client, chat).await;

    let run = started_run(&client, chat).await;
    let reply = steer(&client, chat, CommandId::new_v7(), run, "do something else").await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(approval_status(&client, chat).await, ApprovalStatus::Denied);
    assert!(
        adapter
            .decisions()
            .iter()
            .all(|decision| !decision.answer.allows())
    );
}

#[tokio::test]
async fn accepted_steer_skips_the_pending_question() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .question("question", sample_questions())
            .hang(),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "ask first").await;
    wait_question(&client, chat).await;

    let run = started_run(&client, chat).await;
    let reply = steer(&client, chat, CommandId::new_v7(), run, "do something else").await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(
        question_status(&client, chat).await,
        QuestionStatus::Skipped
    );
}

#[tokio::test]
async fn send_now_declines_the_pending_approval_too() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().approval(
        ask("permission"),
        Script::new().completed(),
        Script::new().hang(),
    ));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "need permission").await;
    wait_approval(&client, chat).await;

    let row = send_new(&client, chat, "queued while waiting").await;
    let run = started_run(&client, chat).await;
    let body = json!({ "expected_run_id": run, "text": "queued while waiting" });
    let reply = client
        .post(&format!("/v1/commands/{row}/steer"), &body)
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(approval_status(&client, chat).await, ApprovalStatus::Denied);
}

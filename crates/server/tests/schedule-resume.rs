#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::ConversationId;
use zenro_contract::run_end::EndReason;

use support::client::Client;
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schedule::{move_clock, now_unix, task, wait_state};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d003";
const HOUR: i64 = 3600;

fn limit_script() -> Script {
    Script::new()
        .session()
        .step(Step::Emit(AdapterEvent::EndReason(EndReason::UsageLimit)))
        .end(TurnEndStatus::Failed, Some("Usage limit reached"))
}

fn full_window(dir: &std::path::Path, resets_at: i64) {
    let stamp = jiff::Timestamp::from_second(resets_at).unwrap().to_string();
    let limits = json!({
        "harness": "fake",
        "windows": [{ "id": "5h", "label": "5 hour", "used_fraction": 1.0, "resets_at": stamp }],
        "plan": null,
        "observed_at": "2026-10-26T08:00:00Z",
    });

    database(dir)
        .execute(
            "INSERT OR REPLACE INTO usage_limits (harness, limits) VALUES ('fake', ?1)",
            [limits.to_string()],
        )
        .unwrap();
}

async fn offer(client: &Client, chat: ConversationId) -> Value {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/schedule/resume"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()["offer"].clone()
}

async fn resume(
    client: &Client,
    chat: ConversationId,
    run_id: &Value,
) -> support::client::HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/schedule/resume"),
            &json!({ "task_id": TASK, "run_id": run_id }),
        )
        .await
}

/* a chat that ended on a limit, restarted so the stored limits are read */
async fn limited_chat(
    dir: &std::path::Path,
    barriers: &std::sync::Arc<Barriers>,
) -> (TestServer, ConversationId) {
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(limit_script());

    let server = TestServer::start(dir, adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "big job").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;
    server.stop();
    full_window(dir, now_unix(barriers) + HOUR);

    (
        TestServer::start(dir, FakeAdapter::new(barriers.clone())),
        chat,
    )
}

#[tokio::test]
async fn a_usage_limit_end_with_a_known_reset_offers_a_resume_that_fires_once() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    assert!(found["resets_at"].is_string(), "{found}");

    let made = resume(&client, chat, &found["run_id"]).await;

    assert_eq!(made.status, 201, "{}", made.body);
    assert_eq!(made.value()["task"]["schedule"]["kind"], "once");
    move_clock(&barriers, HOUR + 120);

    let done = wait_state(&client, TASK, "done").await;

    assert_eq!(done["conversation_id"], chat.to_string());
    assert_eq!(task(&client, TASK).await["enabled"], false);
    server.stop();
}

#[tokio::test]
async fn a_manual_send_to_the_chat_cancels_the_waiting_resume() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    resume(&client, chat, &found["run_id"]).await;
    send_new(&client, chat, "I'll do it myself").await;
    move_clock(&barriers, HOUR + 120);

    let skipped = wait_state(&client, TASK, "skipped").await;

    assert_eq!(skipped["reason"], "chat moved on");
    assert_eq!(task(&client, TASK).await["enabled"], false);
    server.stop();
}

#[tokio::test]
async fn there_is_no_offer_without_a_usage_limit_end_or_a_known_reset() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "fine").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    assert!(offer(&client, chat).await.is_null());
    server.stop();
}

#[tokio::test]
async fn a_resume_for_a_run_that_is_no_longer_the_last_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    support::control::resume(&client, chat).await;

    let later = send_new(&client, chat, "after").await;

    wait_status(&client, chat, later, CommandStatus::Completed).await;

    assert_eq!(resume(&client, chat, &found["run_id"]).await.status, 409);
    server.stop();
}

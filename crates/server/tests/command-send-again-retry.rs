#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::attachment::{PNG, get_bytes, upload};
use support::client::Client;
use support::flow::{create_conversation, queue_next, send, send_new, wait_status};
use support::server::TestServer;
use support::steer::{live_turn, steer};

/* web derives the same pair; see retry-derived-id.test.ts */
const ORIGINAL: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
const RETRY_ID: &str = "638368b8-c50e-80b2-a83d-e30c7bf5a7ab";

fn id(text: &str) -> CommandId {
    serde_json::from_str(&format!("\"{text}\"")).unwrap()
}

async fn post(client: &Client, command: CommandId, path: &str) -> (u16, Value) {
    let reply = client
        .post(&format!("/v1/commands/{command}/{path}"), &json!({}))
        .await;

    (reply.status, reply.value())
}

async fn failed_original(
    client: &Client,
    adapter: &std::sync::Arc<FakeAdapter>,
) -> (ConversationId, CommandId) {
    let chat = create_conversation(client).await;
    let original = id(ORIGINAL);

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );
    assert_eq!(send(client, chat, original, "will fail").await.status, 201);
    wait_status(client, chat, original, CommandStatus::Failed).await;

    (chat, original)
}

#[tokio::test]
async fn send_again_after_a_web_submit_of_the_derived_id_makes_no_second_command_and_runs_it() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;
    let web = send(&client, chat, id(RETRY_ID), "will fail").await;

    assert_eq!(web.status, 201, "{}", web.body);

    let (status, body) = post(&client, original, "send-again").await;

    assert_eq!(status, 200, "{body}");
    assert_eq!(body["command_id"], RETRY_ID, "the same identity");
    wait_status(&client, chat, id(RETRY_ID), CommandStatus::Completed).await;
    assert_eq!(adapter.starts().len(), 2, "the queued retry ran once");
}

#[tokio::test]
async fn a_web_submit_after_send_again_replays_and_never_runs_twice() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;
    let (status, body) = post(&client, original, "send-again").await;

    assert_eq!(status, 200, "{body}");
    assert_eq!(body["command_id"], RETRY_ID);
    wait_status(&client, chat, id(RETRY_ID), CommandStatus::Completed).await;

    let web = send(&client, chat, id(RETRY_ID), "will fail").await;
    let other = send(&client, chat, id(RETRY_ID), "edited").await;

    assert_eq!(web.status, 200, "a replay");
    assert_eq!(other.status, 409, "a conflict");
    assert_eq!(adapter.starts().len(), 2);
}

#[tokio::test]
async fn cancel_after_send_again_is_refused_not_reported_as_done() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let chat = create_conversation(&client).await;
    let original = send_new(&client, chat, "unclear").await;

    wait_status(&client, chat, original, CommandStatus::DispatchUnknown).await;

    let (status, _) = post(&client, original, "send-again").await;

    assert_eq!(status, 200);

    let cancel = client
        .post(
            &format!("/v1/commands/{original}/resolve"),
            &json!({ "action": "cancel" }),
        )
        .await;

    assert_eq!(cancel.status, 400, "{}", cancel.body);
    assert!(
        cancel.body.contains("already sent again"),
        "{}",
        cancel.body
    );
}

#[tokio::test]
async fn send_again_on_a_steer_says_to_send_a_new_message() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let steered = CommandId::new_v7();

    live.adapter.hold_steers(true);
    assert_eq!(
        steer(&client, live.chat, steered, live.run, "nudge")
            .await
            .status,
        201
    );

    let (status, body) = post(&client, steered, "send-again").await;

    assert_eq!(status, 400, "{body}");
    assert!(body.to_string().contains("send a new message instead"));
}

#[tokio::test]
async fn the_original_keeps_its_files_visible_and_downloadable_after_send_again() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let image = upload(&client, chat, "shot.png", "image", "image/png", PNG).await;
    let original = CommandId::new_v7();
    let mut body = queue_next(original, "look");

    body["attachments"] = json!([image]);
    client
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await;
    wait_status(&client, chat, original, CommandStatus::DispatchUnknown).await;

    let (_, again) = post(&client, original, "send-again").await;
    let fresh: CommandId = serde_json::from_value(again["command_id"].clone()).unwrap();

    wait_status(&client, chat, fresh, CommandStatus::Completed).await;

    let shown = support::flow::page(&client, chat)
        .await
        .blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::UserText { attachments, .. } if block.command_id == Some(original) => {
                Some(attachments.len())
            }
            _ => None,
        });
    let (code, _, bytes) = get_bytes(&client, &format!("/v1/attachments/{image}/content")).await;

    assert_eq!(shown, Some(1), "the original still shows its file");
    assert_eq!(code, 200);
    assert_eq!(bytes, PNG);
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use markhor_contract::reply::{AcceptedReply, ErrorReply};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use support::flow::{
    WAIT, create_conversation, for_command, head, journal, queue_next, send, wait_status,
};
use support::server::TestServer;
use support::sse::SseStream;

#[tokio::test]
async fn same_id_same_body_replays_and_different_text_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = CommandId::new_v7();
    let first = send(&client, conversation, command, "hello").await;
    let second = send(&client, conversation, command, "hello").await;

    assert_eq!(first.status, 201);
    assert_eq!(second.status, 200);

    let first: AcceptedReply = first.json();
    let second: AcceptedReply = second.json();

    assert!(!first.replayed);
    assert!(second.replayed);
    assert_eq!(first.receipt, second.receipt);

    let conflict = send(&client, conversation, command, "hello!").await;

    assert_eq!(conflict.status, 409);

    assert_eq!(
        conflict.json::<ErrorReply>().error,
        markhor_contract::reply::ErrorCode::CommandIdConflict
    );

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let events = journal(&client).await;

    assert_eq!(for_command(&events, "command.accepted", command), 1);
    assert_eq!(adapter.starts().len(), 1, "one run despite three posts");
}

#[tokio::test]
async fn lost_reply_retry_proves_the_first_attempt_committed() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let start = head(&client).await;
    let mut events = SseStream::open(&client, &format!("/v1/events?after={start}"), None).await;
    let command = CommandId::new_v7();
    let path = format!("/v1/conversations/{conversation}/commands");

    let raw = client.raw_request(
        "POST",
        &path,
        &[],
        Some(&queue_next(command, "lost").to_string()),
    );

    let mut socket = TcpStream::connect(server.addr).await.unwrap();

    socket.write_all(raw.as_bytes()).await.unwrap();

    let accepted = events.events_until(start + 1, WAIT).await;

    drop(socket);

    assert_eq!(
        accepted[0].command_id,
        Some(command),
        "first attempt committed with no reply read"
    );

    let retry = send(&client, conversation, command, "lost").await;
    let retry: AcceptedReply = retry.json();

    assert!(retry.replayed);
    assert_eq!(retry.receipt.seq, accepted[0].seq);

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    assert_eq!(
        for_command(&journal(&client).await, "command.accepted", command),
        1
    );

    assert_eq!(adapter.starts().len(), 1);
}

#[tokio::test]
async fn conversation_create_is_idempotent_by_id() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "title": "Plan" });
    let first = client.post("/v1/conversations", &body).await;
    let again = client.post("/v1/conversations", &body).await;

    let changed = client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": id, "title": "Other" }),
        )
        .await;

    assert_eq!(first.status, 201);
    assert_eq!(again.status, 200);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(changed.status, 409);
    assert_eq!(changed.value()["error"], "conversation_id_conflict");

    let bad_cwd = client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": ConversationId::new_v7(), "cwd": "relative/dir" }),
        )
        .await;

    assert_eq!(bad_cwd.status, 400);
}

#[tokio::test]
async fn rejected_commands_store_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let before = head(&client).await;
    let path = format!("/v1/conversations/{conversation}/commands");
    let mut steer = queue_next(CommandId::new_v7(), "steer it");
    let mut foreign = queue_next(CommandId::new_v7(), "x");

    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": RunId::new_v7(),
    });

    steer["kind"] = json!("steer");
    steer["expected_run_id"] = json!(RunId::new_v7());
    foreign["expected_environment_id"] = json!(uuid::Uuid::now_v7());

    let cases = [
        (client.post(&path, &steer).await, 409, "run_mismatch"),
        (
            client.post(&path, &foreign).await,
            409,
            "environment_mismatch",
        ),
        (
            client
                .post(&path, &queue_next(CommandId::new_v7(), "  "))
                .await,
            400,
            "invalid",
        ),
        (client.post(&path, &interrupt).await, 409, "run_mismatch"),
        (
            client.post(&path, &json!({ "kind": "queue_next" })).await,
            400,
            "invalid",
        ),
        (
            send(&client, ConversationId::new_v7(), CommandId::new_v7(), "x").await,
            404,
            "not_found",
        ),
    ];

    for (reply, status, code) in cases {
        assert_eq!(reply.status, status, "{}", reply.body);
        assert_eq!(reply.value()["error"], code);
        assert!(reply.value()["environment_id"].is_string());
    }

    assert_eq!(head(&client).await, before, "nothing journaled");
}

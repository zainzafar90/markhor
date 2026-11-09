use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::adapter::AdapterNote;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{WAIT, create_conversation, journal, of_type, send_new, wait_status};
use crate::support::server::TestServer;

pub fn steer_body(command_id: CommandId, run_id: RunId, text: &str) -> Value {
    json!({
        "command_id": command_id,
        "kind": "steer",
        "text": text,
        "settings": { "model": null },
        "expected_run_id": run_id,
    })
}

pub async fn steer(
    client: &Client,
    chat: ConversationId,
    command_id: CommandId,
    run_id: RunId,
    text: &str,
) -> HttpReply {
    let path = format!("/v1/conversations/{chat}/commands");

    client
        .post(&path, &steer_body(command_id, run_id, text))
        .await
}

/* the run of the chat's latest run.started */
pub async fn started_run(client: &Client, chat: ConversationId) -> RunId {
    let deadline = Instant::now() + WAIT;

    loop {
        let events = journal(client).await;
        let started = of_type(&events, "run.started")
            .into_iter()
            .rev()
            .find(|event| event.conversation_id == Some(chat))
            .and_then(|event| event.run_id);

        if let Some(run_id) = started {
            return run_id;
        }

        assert!(Instant::now() < deadline, "no run started");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub struct Live {
    pub server: TestServer,
    pub adapter: Arc<FakeAdapter>,
    pub chat: ConversationId,
    pub first: CommandId,
    pub run: RunId,
}

/* a turn paused mid-stream, ready to steer */
pub async fn live_turn(dir: &std::path::Path) -> Live {
    let adapter = FakeAdapter::new(Barriers::new());
    let script = Script::new()
        .session()
        .text("before ")
        .barrier(Point::MidStream)
        .text("after")
        .completed();

    adapter.push_script(script);
    adapter.barriers().arm(Point::MidStream);

    let server = TestServer::start(dir, adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "build it").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;

    Live {
        server,
        adapter,
        chat,
        first,
        run,
    }
}

/* one delivered and one requeued steer */
pub async fn steer_flow(client: &Client, adapter: &FakeAdapter) {
    let chat = create_conversation(client).await;
    let script = Script::new()
        .session()
        .text("steering ")
        .barrier(Point::MidStream)
        .completed();

    adapter.push_script(script);
    adapter.barriers().arm(Point::MidStream);
    send_new(client, chat, "steer flow").await;
    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(client, chat).await;
    let taken = CommandId::new_v7();
    let missed = CommandId::new_v7();

    assert_eq!(steer(client, chat, taken, run, "taken").await.status, 201);
    wait_status(client, chat, taken, CommandStatus::Delivered).await;

    let row = send_new(client, chat, "sent now").await;
    let body = json!({ "expected_run_id": run, "text": "sent now" });
    let promoted = client
        .post(&format!("/v1/commands/{row}/steer"), &body)
        .await;

    assert_eq!(promoted.status, 200, "{}", promoted.body);
    wait_status(client, chat, row, CommandStatus::Delivered).await;
    adapter.hold_steers(true);
    assert_eq!(steer(client, chat, missed, run, "missed").await.status, 201);
    adapter.barriers().release(Point::MidStream);
    wait_status(client, chat, missed, CommandStatus::Completed).await;
    adapter.hold_steers(false);
    parked_reply(client, adapter, chat).await;
    parked_tool(client, adapter, chat).await;
}

/* a parked agent's tool call, a notice block */
pub async fn parked_tool(client: &Client, adapter: &FakeAdapter, chat: ConversationId) {
    let note = AdapterNote::ParkedToolCall {
        conversation_id: chat,
        text: "Used Bash: ls".to_owned(),
    };

    assert!(adapter.notes.send(note).await);

    let deadline = Instant::now() + WAIT;

    loop {
        let events = journal(client).await;
        let recorded = of_type(&events, "conversation.parked_tool");

        if let Some(event) = recorded.first() {
            let body = serde_json::to_value(event).unwrap();

            assert_eq!(body["data"]["text"], "Used Bash: ls");
            assert!(body["run_id"].is_null());

            return;
        }

        assert!(Instant::now() < deadline, "no parked tool call recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/* a parked agent's own turn, its own block */
pub async fn parked_reply(client: &Client, adapter: &FakeAdapter, chat: ConversationId) {
    let note = AdapterNote::ParkedReply {
        conversation_id: chat,
        text: "background work finished".to_owned(),
    };

    assert!(adapter.notes.send(note).await);

    let deadline = Instant::now() + WAIT;

    while of_type(&journal(client).await, "conversation.parked_reply").is_empty() {
        assert!(Instant::now() < deadline, "no parked reply recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

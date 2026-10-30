use std::time::{Duration, Instant};

use markhor_contract::block::{BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::reply::EnvironmentInfo;
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::sse::SseStream;

pub const WAIT: Duration = Duration::from_secs(10);

pub async fn create_conversation(client: &Client) -> ConversationId {
    let id = ConversationId::new_v7();
    let reply = client
        .post("/v1/conversations", &json!({ "conversation_id": id }))
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

pub fn queue_next(command_id: CommandId, text: &str) -> Value {
    json!({
        "command_id": command_id,
        "kind": "queue_next",
        "text": text,
        "settings": { "model": null },
    })
}

pub async fn send(
    client: &Client,
    conversation: ConversationId,
    command_id: CommandId,
    text: &str,
) -> HttpReply {
    let path = format!("/v1/conversations/{conversation}/commands");

    client.post(&path, &queue_next(command_id, text)).await
}

pub async fn send_new(client: &Client, conversation: ConversationId, text: &str) -> CommandId {
    let command_id = CommandId::new_v7();
    let reply = send(client, conversation, command_id, text).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    command_id
}

pub async fn set_subagents(
    client: &Client,
    conversation: ConversationId,
    value: &str,
) -> HttpReply {
    let path = format!("/v1/conversations/{conversation}/settings");

    client.post(&path, &json!({ "subagents": value })).await
}

pub async fn mark(client: &Client, conversation: ConversationId, body: Value) -> HttpReply {
    let path = format!("/v1/conversations/{conversation}/marks");

    client.post(&path, &body).await
}

pub async fn page(client: &Client, conversation: ConversationId) -> BlockPage {
    page_before(client, conversation, None).await
}

async fn page_before(
    client: &Client,
    conversation: ConversationId,
    before: Option<u64>,
) -> BlockPage {
    let cursor = before
        .map(|ordinal| format!("?before={ordinal}"))
        .unwrap_or_default();
    let reply = client
        .get(&format!("/v1/conversations/{conversation}/blocks{cursor}"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

pub async fn command_status(
    client: &Client,
    conversation: ConversationId,
    command_id: CommandId,
) -> CommandStatus {
    let mut before = None;

    loop {
        let page = page_before(client, conversation, before).await;
        let status = page.blocks.iter().find_map(|block| match block.kind {
            BlockKind::UserText { status, .. } if block.command_id == Some(command_id) => {
                Some(status)
            }
            _ => None,
        });

        if let Some(status) = status {
            return status;
        }

        before = Some(page.next_before.expect("user block for command"));
    }
}

pub async fn wait_status(
    client: &Client,
    conversation: ConversationId,
    command_id: CommandId,
    expected: CommandStatus,
) {
    let deadline = Instant::now() + WAIT;

    loop {
        let status = command_status(client, conversation, command_id).await;

        if status == expected {
            return;
        }

        assert!(
            Instant::now() < deadline,
            "command stayed {status:?}, wanted {expected:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub async fn head(client: &Client) -> u64 {
    let info: EnvironmentInfo = client.get("/v1/environment").await.json();

    info.seq
}

pub async fn journal(client: &Client) -> Vec<EventEnvelope> {
    let head = head(client).await;

    if head == 0 {
        return Vec::new();
    }

    let mut stream = SseStream::open(client, "/v1/events?after=0", None).await;

    stream.events_until(head, WAIT).await
}

pub fn of_type<'a>(events: &'a [EventEnvelope], event_type: &str) -> Vec<&'a EventEnvelope> {
    events
        .iter()
        .filter(|event| serde_json::to_value(event).unwrap()["type"] == event_type)
        .collect()
}

pub fn for_command(events: &[EventEnvelope], event_type: &str, command_id: CommandId) -> usize {
    of_type(events, event_type)
        .into_iter()
        .filter(|event| event.command_id == Some(command_id))
        .count()
}

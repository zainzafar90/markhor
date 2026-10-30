use markhor_adapter_fake::FakeAdapter;
use markhor_contract::block::BlockKind;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use crate::support::bookmark::{block_id, chat_with_turns, turns};
use crate::support::client::{Client, HttpReply};
use crate::support::flow::page;

/* the client's own view of the newest shown user message */
pub async fn shown(client: &Client, chat: ConversationId) -> u64 {
    turns(client, chat, 400).await.last_ordinal
}

pub async fn rewind(
    client: &Client,
    chat: ConversationId,
    command: CommandId,
    block: &str,
    expected: u64,
    files: Option<Vec<&str>>,
) -> HttpReply {
    let mut body = json!({ "command_id": command, "block_id": block, "expected": expected });

    if let Some(files) = files {
        let seen = preview(client, chat, block).await.value();
        let choices: Vec<Value> = files
            .iter()
            .map(|path| {
                let identity = seen["files"]["files"]
                    .as_array()
                    .and_then(|items| items.iter().find(|item| item["path"] == *path))
                    .map(|item| item["identity"].clone())
                    .unwrap_or_else(|| json!("unavailable"));

                json!({ "path": path, "identity": identity })
            })
            .collect();

        body["files"] = json!(choices);
    }

    client
        .post(&format!("/v1/conversations/{chat}/rewind"), &body)
        .await
}

pub async fn preview(client: &Client, chat: ConversationId, block: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/rewind-preview"),
            &json!({ "block_id": block }),
        )
        .await
}

pub async fn undo(client: &Client, chat: ConversationId, rewind: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/rewind/{rewind}/undo"),
            &json!({}),
        )
        .await
}

pub async fn rewind_state(client: &Client, chat: ConversationId) -> Value {
    client
        .get(&format!("/v1/conversations/{chat}/rewind"))
        .await
        .value()
}

pub async fn fork(
    client: &Client,
    chat: ConversationId,
    new_chat: ConversationId,
    block: &str,
) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/fork"),
            &json!({ "conversation_id": new_chat, "block_id": block }),
        )
        .await
}

/* user messages oldest first, with whether a rewind folded them */
pub async fn user_rows(client: &Client, chat: ConversationId) -> Vec<(String, bool)> {
    let mut rows: Vec<(u64, String, bool)> = page(client, chat)
        .await
        .blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::UserText { text, .. } => {
                Some((block.ordinal, text.clone(), block.rewound.is_some()))
            }
            _ => None,
        })
        .collect();

    rows.sort_by_key(|row| row.0);
    rows.into_iter()
        .map(|(_, text, hidden)| (text, hidden))
        .collect()
}

/* one rewind, its undo and a fork, for the event goldens */
pub async fn rewind_flow(client: &Client, adapter: &FakeAdapter) {
    adapter.track_native_turns();
    let (chat, commands) = chat_with_turns(client, 2).await;
    let block = block_id(commands[1]);
    let expected = shown(client, chat).await;
    let reply = rewind(client, chat, CommandId::new_v7(), &block, expected, None).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let rewind_id = reply.value()["state"]["rewind_id"]
        .as_str()
        .unwrap_or_default()
        .to_owned();

    assert_eq!(undo(client, chat, &rewind_id).await.status, 200);

    let copy = ConversationId::new_v7();

    assert_eq!(fork(client, chat, copy, &block).await.status, 201);
}

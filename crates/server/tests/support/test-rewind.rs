use serde_json::{Value, json};
use zenro_contract::block::BlockKind;
use zenro_contract::ids::{CommandId, ConversationId};

use crate::support::bookmark::turns;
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
        body["files"] = json!(files);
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

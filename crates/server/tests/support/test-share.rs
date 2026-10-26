use serde_json::{Value, json};
use zenro_contract::ids::ConversationId;
use zenro_contract::share::{ShareBody, ShareExport};

use crate::support::client::{Client, HttpReply};

pub fn request(format: &str) -> Value {
    json!({
        "format": format,
        "include": {
            "tools": true,
            "tool_output": false,
            "thinking": false,
            "images": false,
            "bookmarks": false
        },
        "utc_offset_minutes": 0,
        "preview": false
    })
}

pub async fn share_raw(client: &Client, chat: &str, body: &Value) -> HttpReply {
    client
        .post(&format!("/v1/conversations/{chat}/share"), body)
        .await
}

pub async fn share(client: &Client, chat: ConversationId, body: &Value) -> ShareExport {
    let reply = share_raw(client, &chat.to_string(), body).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

pub fn markdown(export: &ShareExport) -> &str {
    match &export.body {
        ShareBody::Markdown { text } => text,
        ShareBody::Items { .. } => panic!("expected a Markdown body"),
    }
}

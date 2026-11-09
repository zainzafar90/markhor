use markhor_contract::ids::ConversationId;
use markhor_contract::share::{ShareBody, ShareExport};
use serde_json::{Value, json};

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

fn query_of(body: &Value) -> String {
    let mut pairs: Vec<(String, String)> = Vec::new();

    for (key, value) in body.as_object().into_iter().flatten() {
        match value {
            Value::Object(inner) => pairs.extend(inner.iter().map(|(k, v)| (k.clone(), text(v)))),
            other => pairs.push((key.clone(), text(other))),
        }
    }

    pairs
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

pub async fn share_raw(client: &Client, chat: &str, body: &Value) -> HttpReply {
    client
        .get(&format!(
            "/v1/conversations/{chat}/share?{}",
            query_of(body)
        ))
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

pub async fn share_image(client: &Client, chat: ConversationId, index: usize) -> (u16, Vec<u8>) {
    let path = format!("/v1/conversations/{chat}/share/images/{index}");
    let (status, _, bytes) = crate::support::attachment::get_bytes(client, &path).await;

    (status, bytes)
}

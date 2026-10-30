use markhor_contract::attachment::AttachmentStatus;
use markhor_contract::ids::{AttachmentId, ConversationId};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::support::client::{Client, HttpReply, parse_reply};

pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDRfake-png-body";
pub const CHUNK: usize = 4 * 1024 * 1024;

pub fn new_body(id: AttachmentId, name: &str, kind: &str, mime: &str, size: usize) -> Value {
    json!({
        "attachment_id": id,
        "name": name,
        "mime": mime,
        "kind": kind,
        "size": size,
    })
}

pub async fn create(client: &Client, chat: ConversationId, body: &Value) -> HttpReply {
    client
        .post(&format!("/v1/conversations/{chat}/attachments"), body)
        .await
}

/* binary bodies: the shared client sends text */
pub async fn put_chunk(
    client: &Client,
    id: AttachmentId,
    offset: usize,
    bytes: &[u8],
) -> HttpReply {
    let path = format!("/v1/attachments/{id}/content?offset={offset}");
    let (status, head, body) = exchange_bytes(client, "PUT", &path, Some(bytes)).await;

    parse_reply(&format!(
        "HTTP/1.1 {status} X\r\n{head}\r\n\r\n{}",
        String::from_utf8_lossy(&body)
    ))
}

pub async fn get_bytes(client: &Client, path: &str) -> (u16, String, Vec<u8>) {
    exchange_bytes(client, "GET", path, None).await
}

/* create, then every chunk in order */
pub async fn upload(
    client: &Client,
    chat: ConversationId,
    name: &str,
    kind: &str,
    mime: &str,
    bytes: &[u8],
) -> AttachmentId {
    let id = AttachmentId::new_v7();
    let created = create(client, chat, &new_body(id, name, kind, mime, bytes.len())).await;

    assert_eq!(created.status, 200, "{}", created.body);

    for (index, chunk) in bytes.chunks(CHUNK).enumerate() {
        let reply = put_chunk(client, id, index * CHUNK, chunk).await;

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    let status: AttachmentStatus = client.get(&format!("/v1/attachments/{id}")).await.json();

    assert_eq!(status.received, bytes.len() as u64);

    id
}

async fn exchange_bytes(
    client: &Client,
    method: &str,
    path: &str,
    body: Option<&[u8]>,
) -> (u16, String, Vec<u8>) {
    let mut raw = format!(
        "{method} {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        client.addr
    )
    .into_bytes();

    if let Some(token) = &client.token {
        raw.extend(format!("Authorization: Bearer {token}\r\n").into_bytes());
    }

    let body = body.unwrap_or_default();

    raw.extend(format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes());
    raw.extend_from_slice(body);

    let mut stream = TcpStream::connect(client.addr).await.unwrap();

    stream.write_all(&raw).await.unwrap();

    let mut reply = Vec::new();

    stream.read_to_end(&mut reply).await.unwrap();

    let split = reply
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .unwrap();
    let head = String::from_utf8(reply[..split].to_vec()).unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    let headers = head
        .split_once("\r\n")
        .map(|(_, rest)| rest.to_owned())
        .unwrap_or_default();

    (status, headers, reply[split + 4..].to_vec())
}

use std::path::PathBuf;
use std::time::Duration;

use base64ct::{Base64, Encoding};
use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::terminal::{TerminalInputReply, TerminalList};
use serde_json::json;

use crate::support::client::{Client, HttpReply};
use crate::support::server::TestServer;
use crate::support::sse::{SseFrame, SseStream};
use crate::support::workspace::{home, make_repo, new_chat, open_project};

const WAIT: Duration = Duration::from_secs(20);

/* a chat in a fresh repo; the folder is where its shell must start */
pub async fn chat(client: &Client, server: &TestServer, name: &str) -> (ConversationId, PathBuf) {
    let folder = make_repo(&home(server).join(name));
    let project = open_project(client, &folder).await;
    let (chat, reply) = new_chat(client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    (chat, folder)
}

pub async fn open(client: &Client, chat: ConversationId, id: TerminalId) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/terminals"),
            &json!({ "terminal_id": id, "cols": 80, "rows": 24 }),
        )
        .await
}

pub async fn list(client: &Client, chat: ConversationId) -> TerminalList {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/terminals"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

/* one typing client of one terminal: numbered writes */
pub struct Shell {
    pub id: TerminalId,
    pub chat: ConversationId,
    pub client_id: String,
    pub seq: u64,
}

impl Shell {
    pub async fn start(client: &Client, chat: ConversationId) -> Self {
        let id = TerminalId::new_v7();
        let reply = open(client, chat, id).await;

        assert_eq!(reply.status, 201, "{}", reply.body);

        Self {
            id,
            chat,
            client_id: format!("test-{id}"),
            seq: 0,
        }
    }

    pub async fn send_raw(&self, client: &Client, seq: u64, bytes: &[u8]) -> HttpReply {
        client
            .post(
                &format!("/v1/terminals/{}/input", self.id),
                &json!({
                    "client_id": self.client_id,
                    "seq": seq,
                    "data": Base64::encode_string(bytes),
                }),
            )
            .await
    }

    pub async fn type_text(&mut self, client: &Client, text: &str) -> HttpReply {
        let reply = self.send_raw(client, self.seq, text.as_bytes()).await;

        if reply.status == 200 && reply.json::<TerminalInputReply>().applied {
            self.seq += 1;
        }

        reply
    }

    pub async fn close(&self, client: &Client) -> HttpReply {
        client
            .post(&format!("/v1/terminals/{}/close", self.id), &json!({}))
            .await
    }
}

/* what a viewer's stream has shown so far */
pub struct Watch {
    stream: SseStream,
    pub seen: String,
    pub last_id: Option<String>,
    pub events: Vec<String>,
}

impl Watch {
    pub async fn open(client: &Client, id: TerminalId, after: Option<u64>) -> Self {
        let query = after.map(|at| format!("?after={at}")).unwrap_or_default();
        let stream =
            SseStream::open(client, &format!("/v1/terminals/{id}/output{query}"), None).await;

        assert_eq!(stream.status, 200);

        Self {
            stream,
            seen: String::new(),
            last_id: None,
            events: Vec::new(),
        }
    }

    pub async fn frame(&mut self, wait: Duration) -> Option<SseFrame> {
        let frame = self.stream.next(wait).await?;

        self.last_id = frame.id.clone().or(self.last_id.take());
        self.events.push(frame.event.clone().unwrap_or_default());

        if matches!(frame.event.as_deref(), Some("output" | "snapshot")) {
            let data = frame_data(&frame);

            self.seen.push_str(&String::from_utf8_lossy(&data));
        }

        Some(frame)
    }

    /* reads until the shell has shown `needle` */
    pub async fn until(&mut self, needle: &str) -> String {
        let start = std::time::Instant::now();

        while !self.seen.contains(needle) {
            assert!(
                start.elapsed() < WAIT,
                "never saw {needle:?} in {:?}",
                self.seen
            );
            self.frame(Duration::from_secs(2)).await;
        }

        self.seen.clone()
    }

    pub async fn until_event(&mut self, name: &str) -> SseFrame {
        let start = std::time::Instant::now();

        loop {
            assert!(start.elapsed() < WAIT, "never saw event {name}");

            if let Some(frame) = self.frame(Duration::from_secs(2)).await
                && frame.event.as_deref() == Some(name)
            {
                return frame;
            }
        }
    }
}

pub fn frame_data(frame: &SseFrame) -> Vec<u8> {
    let value: serde_json::Value = serde_json::from_str(&frame.data).unwrap();

    Base64::decode_vec(value["data"].as_str().unwrap()).unwrap()
}

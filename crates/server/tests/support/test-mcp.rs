use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::TurnRequest;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, ConversationId, ProjectId};

use crate::support::client::{Client, HttpReply, parse_reply};
use crate::support::flow::send_new;
use crate::support::server::TestServer;
use crate::support::workspace::{home, make_repo, new_chat, open_project};

pub struct McpWorld {
    pub server: TestServer,
    pub fake: Arc<FakeAdapter>,
    pub client: Client,
    pub project: ProjectId,
    _dir: TempDir,
}

pub struct ToolReply {
    pub is_error: bool,
    pub text: String,
}

impl ToolReply {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text)
            .unwrap_or_else(|error| panic!("tool text is not json ({error}): {}", self.text))
    }
}

/* a chat with a live run, and the way back in its token gives */
pub struct Caller {
    pub chat: ConversationId,
    pub command: CommandId,
    pub mcp: McpClient,
}

#[derive(Clone)]
pub struct McpClient {
    client: Client,
}

impl McpWorld {
    pub async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let fake = FakeAdapter::new(Barriers::new());
        let server = TestServer::start(dir.path(), fake.clone());

        Self::finish(dir, fake, server).await
    }

    /* each extra harness is a fake standing in for that agent */
    pub async fn start_with(extra: &[Harness]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let fake = FakeAdapter::new(Barriers::new());
        let mut fakes = vec![(Harness::Fake, fake.clone())];

        for harness in extra {
            fakes.push((*harness, FakeAdapter::new(fake.barriers())));
        }

        let server = TestServer::start_harnesses(dir.path(), fakes);

        Self::finish(dir, fake, server).await
    }

    async fn finish(dir: TempDir, fake: Arc<FakeAdapter>, server: TestServer) -> Self {
        let client = server.client();
        let repo = make_repo(&home(&server).join("site"));
        let project = open_project(&client, &repo).await;

        Self {
            server,
            fake,
            client,
            project,
            _dir: dir,
        }
    }

    pub async fn set_tools(&self, enabled: bool) -> HttpReply {
        let path = format!("/v1/projects/{}/agent-tools", self.project);

        self.client
            .post(&path, &json!({ "enabled": enabled }))
            .await
    }

    /* the first prompt decides the fake's behaviour: [fake:hang] keeps it live */
    pub async fn caller(&self, prompt: &str) -> Caller {
        let (chat, reply) = new_chat(&self.client, self.project, "in_folder").await;

        assert_eq!(reply.status, 201, "{}", reply.body);
        let command = send_new(&self.client, chat, prompt).await;
        let request = self.started(chat).await;
        let attach = request.spawn.mcp.expect("tools are on for this project");

        Caller {
            chat,
            command,
            mcp: McpClient::at(&attach.url, attach.token.reveal()),
        }
    }

    pub async fn set_mode(&self, chat: ConversationId, mode: &str) {
        let path = format!("/v1/conversations/{chat}/settings");
        let reply = self
            .client
            .post(&path, &json!({ "permission_mode": mode }))
            .await;

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    pub fn database(&self) -> rusqlite::Connection {
        crate::support::recovery::database(&self.server.data_dir)
    }

    pub async fn started(&self, chat: ConversationId) -> TurnRequest {
        let deadline = Instant::now() + Duration::from_secs(10);

        loop {
            let found = self
                .fake
                .starts()
                .into_iter()
                .find(|request| request.conversation_id == chat);

            if let Some(request) = found {
                return request;
            }

            assert!(Instant::now() < deadline, "no run started for {chat}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

impl McpClient {
    pub fn at(url: &str, token: &str) -> Self {
        let address: SocketAddr = url
            .trim_start_matches("http://")
            .trim_end_matches("/mcp")
            .parse()
            .expect("the url holds a socket address");

        Self {
            client: Client {
                addr: address,
                token: Some(token.to_owned()),
                prefix: String::new(),
            },
        }
    }

    pub async fn raw(&self, body: &Value) -> HttpReply {
        self.client.post("/mcp", body).await
    }

    pub async fn rpc(&self, method: &str, params: Value) -> Value {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let reply = self.raw(&body).await;

        assert_eq!(reply.status, 200, "{}", reply.body);

        reply.value()
    }

    pub async fn call(&self, tool: &str, args: Value) -> ToolReply {
        let reply = self
            .rpc("tools/call", json!({ "name": tool, "arguments": args }))
            .await;
        let result = &reply["result"];

        ToolReply {
            is_error: result["isError"].as_bool().expect("a tool result"),
            text: result["content"][0]["text"]
                .as_str()
                .unwrap_or("")
                .to_owned(),
        }
    }

    pub async fn ok(&self, tool: &str, args: Value) -> Value {
        let reply = self.call(tool, args).await;

        assert!(!reply.is_error, "{tool} failed: {}", reply.text);

        reply.json()
    }

    /* the Host header is the caller's, as a rebinding page would send it */
    pub async fn raw_with_host(&self, host: &str, body: &Value) -> HttpReply {
        let text = body.to_string();
        let request = format!(
            "POST /mcp HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{text}",
            self.client.token.clone().unwrap_or_default(),
            text.len()
        );
        let mut stream = TcpStream::connect(self.client.addr).await.unwrap();
        let mut bytes = Vec::new();

        stream.write_all(request.as_bytes()).await.unwrap();
        stream.read_to_end(&mut bytes).await.unwrap();

        parse_reply(&String::from_utf8(bytes).unwrap())
    }

    pub async fn ping_status(&self) -> u16 {
        self.raw(&json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
            .await
            .status
    }

    /* a revoke lands just after the run is recorded */
    pub async fn wait_until_refused(&self) {
        let deadline = Instant::now() + Duration::from_secs(5);

        while self.ping_status().await != 401 {
            assert!(Instant::now() < deadline, "the token still works");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

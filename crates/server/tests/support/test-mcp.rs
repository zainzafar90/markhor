use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::TurnRequest;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, ProjectId};
use serde_json::json;
use tempfile::TempDir;

use crate::support::client::{Client, HttpReply};
use crate::support::flow::send_new;
pub use crate::support::mcp_client::McpClient;
use crate::support::server::TestServer;
use crate::support::workspace::{home, make_repo, new_chat, open_project};

pub struct McpWorld {
    pub server: TestServer,
    pub fake: Arc<FakeAdapter>,
    pub client: Client,
    pub project: ProjectId,
    _dir: TempDir,
}

pub struct Caller {
    pub chat: ConversationId,
    pub command: CommandId,
    pub mcp: McpClient,
}

impl McpWorld {
    pub async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let fake = FakeAdapter::new(Barriers::new());
        let server = TestServer::start(dir.path(), fake.clone());

        Self::finish(dir, fake, server).await
    }

    /* each extra harness is a fake standing in */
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

    pub async fn post_switches(&self, body: serde_json::Value) -> HttpReply {
        let path = format!("/v1/projects/{}/agent-tools", self.project);

        self.client.post(&path, &body).await
    }

    /* first prompt decides fake's behaviour; [fake:hang] stays live */
    pub async fn caller(&self, prompt: &str) -> Caller {
        self.caller_in(prompt, "in_folder").await
    }

    pub async fn caller_in(&self, prompt: &str, mode: &str) -> Caller {
        let (chat, reply) = new_chat(&self.client, self.project, mode).await;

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

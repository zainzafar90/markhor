#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_mobile::{
    CardStatus, ChangeScope, ClientListener, CredentialVault, MarkhorClient, VaultError,
};
use markhor_server::{
    Adapters, AgentCliConfig, RECONCILE_TIMEOUT, ServerConfig, TerminalConfig, WorkspaceRoots,
    start_server,
};
use serde_json::{Value, json};

pub const WAIT: Duration = Duration::from_secs(15);

#[derive(Default)]
pub struct MemoryVault(pub Mutex<Option<String>>);

impl CredentialVault for MemoryVault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = Some(record);
        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

#[derive(Default)]
pub struct Calls(pub Mutex<u32>);

impl ClientListener for Calls {
    fn on_change(&self, _scope: ChangeScope) {
        *self.0.lock().unwrap() += 1;
    }
}

pub struct Owner {
    pub http: reqwest::Client,
    pub base: String,
    pub token: String,
}

impl Owner {
    pub async fn post(&self, path: &str, body: Value) -> Value {
        let reply = self
            .http
            .post(format!("{}{path}", self.base))
            .bearer_auth(&self.token)
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .send()
            .await
            .unwrap();
        let status = reply.status();
        let text = reply.text().await.unwrap();

        assert!(status.is_success(), "{path} {status} {text}");
        serde_json::from_str(&text).unwrap_or(Value::Null)
    }

    pub async fn get(&self, path: &str) -> Value {
        let reply = self
            .http
            .get(format!("{}{path}", self.base))
            .bearer_auth(&self.token)
            .send()
            .await
            .unwrap();

        serde_json::from_str(&reply.text().await.unwrap()).unwrap()
    }

    pub async fn chat(&self, text: &str) -> String {
        let id = uuid_text();

        self.post("/v1/conversations", json!({ "conversation_id": id }))
            .await;
        self.post(
            &format!("/v1/conversations/{id}/commands"),
            json!({ "command_id": uuid_text(), "kind": "queue_next", "text": text,
                    "settings": { "model": null } }),
        )
        .await;

        id
    }
}

pub fn uuid_text() -> String {
    markhor_contract::ids::CommandId::new_v7().to_string()
}

pub async fn until<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;

    loop {
        if let Some(found) = probe() {
            return found;
        }

        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

pub fn status_of(client: &MarkhorClient, id: &str) -> Option<CardStatus> {
    let snapshot = client.inbox_snapshot();

    snapshot
        .cards
        .into_iter()
        .chain(snapshot.shelf)
        .find(|card| card.id == id)
        .map(|card| card.status)
}

pub async fn start(dir: &std::path::Path) -> (markhor_server::RunningServer, Owner) {
    let adapter = FakeAdapter::new(Barriers::new());
    let allow = Script::new().text("ran it").completed();
    let deny = Script::new().text("refused").completed();

    adapter.push_script(Script::new().session().text("before").approval(
        ["a1", "Bash", "touch markhor-approval-test"],
        allow,
        deny,
    ));
    adapter.push_script(Script::new().session().text("hello").completed());
    adapter.push_script(
        Script::new()
            .session()
            .reasoning("Checking the files")
            .context(500, Some(1000))
            .tool_call("t1", "Bash", r#"{"command":"ls -la"}"#)
            .tool_result("t1", false, "a b c")
            .tool_call("t2", "Read", r#"{"file_path":"/w/a.rs"}"#)
            .tool_result("t2", false, "x")
            .text("Done with **bold** and `code`:\n\n- one\n- two\n")
            .completed(),
    );

    for _ in 0..60 {
        adapter.push_script(Script::new().session().text("again").completed());
    }

    start_with(dir, adapter).await
}

pub async fn start_with(
    dir: &std::path::Path,
    adapter: Arc<FakeAdapter>,
) -> (markhor_server::RunningServer, Owner) {
    start_agents(dir, vec![(Harness::Fake, adapter)]).await
}

/* the first agent is the server's default */
pub async fn start_agents(
    dir: &std::path::Path,
    agents: Vec<(Harness, Arc<FakeAdapter>)>,
) -> (markhor_server::RunningServer, Owner) {
    let barriers = agents[0].1.barriers();
    let home = dir.join("home");

    std::fs::create_dir_all(&home).unwrap();

    let agents = agents
        .into_iter()
        .map(|(harness, adapter)| (harness, adapter as Arc<dyn Adapter>))
        .collect();
    let adapters = Adapters::new(agents).unwrap();
    let server = start_server(ServerConfig {
        bind: "127.0.0.1:0".parse().unwrap(),
        data_dir: dir.to_path_buf(),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters,
        barriers,
        reconcile_timeout: RECONCILE_TIMEOUT,
        roots: WorkspaceRoots::resolve(&home, None).unwrap(),
        terminal: TerminalConfig::from_process(false),
        agent_cli: AgentCliConfig::from_process(),
    })
    .await
    .unwrap();
    let owner = Owner {
        http: reqwest::Client::new(),
        base: format!("http://{}", server.addr),
        token: server.token().to_owned(),
    };

    (server, owner)
}

#[path = "chat.rs"]
pub mod chat;
#[allow(unused_imports)]
pub use chat::{assistant_texts, open, pair, rows_of, wait_for_approval};

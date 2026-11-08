use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::Adapter;
use markhor_contract::agent_cli::{AgentCliList, AgentCliView, AgentUpdateView, UpdateOutcome};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_server::{Adapters, AgentCliConfig, RECONCILE_TIMEOUT};
use serde_json::json;

use crate::support::client::Client;
use crate::support::server::TestServer;
use crate::support::server_launch::Launch;

pub struct Fakes {
    pub dir: PathBuf,
    pub log: PathBuf,
}

impl Fakes {
    pub fn new(root: &Path) -> Self {
        Self::in_dir(root, root.join("fake-bin"))
    }

    /* a codex install its own updater recognises */
    pub fn standalone(root: &Path) -> Self {
        Self::in_dir(root, root.join("packages/standalone/bin"))
    }

    fn in_dir(root: &Path, dir: PathBuf) -> Self {
        std::fs::create_dir_all(&dir).unwrap();

        Self {
            log: root.join("calls.log"),
            dir,
        }
    }

    pub fn install(&self, name: &str, body: &str) -> PathBuf {
        write_script(
            &self.dir,
            name,
            &format!("echo \"$@\" >> '{}'\n{body}", self.log.display()),
        )
    }

    pub fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn count(&self, call: &str) -> usize {
        self.calls()
            .iter()
            .filter(|line| line.as_str() == call)
            .count()
    }

    pub fn config(&self, usual: Vec<PathBuf>) -> AgentCliConfig {
        AgentCliConfig {
            path: Some(self.dir.clone().into_os_string()),
            overrides: HashMap::new(),
            usual_dirs: usual,
            probe_limit: Duration::from_secs(5),
            update_limit: Duration::from_secs(30),
            registry: None,
        }
    }
}

/* a fresh script can fail ETXTBSY */
pub fn write_script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    let text = format!("#!/bin/sh\n[ \"$1\" = --rig-ready ] && exit 0\n{body}\n");

    std::fs::write(&path, text).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

    for _ in 0..200 {
        match std::process::Command::new(&path)
            .arg("--rig-ready")
            .output()
        {
            Err(error) if error.raw_os_error() == Some(libc::ETXTBSY) => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("fake cli cannot run: {error}"),
            Ok(_) => return path,
        }
    }

    panic!("fake cli stayed busy");
}

pub fn claude(version: &str, auth: &str, update: &str) -> String {
    format!(
        "case \"$1\" in\n--version) echo '{version} (Claude Code)';;\nauth) echo '{auth}';;\nupdate) {update};;\nesac"
    )
}

pub const SIGNED_IN: &str =
    r#"{"loggedIn":true,"email":"zain@example.com","token":"sk-live-0123456789abcdefghij"}"#;

pub fn server(
    root: &Path,
    fakes: &[(Harness, Arc<FakeAdapter>)],
    agent_cli: AgentCliConfig,
) -> TestServer {
    let barriers = fakes[0].1.barriers();
    let entries = fakes
        .iter()
        .map(|(harness, fake)| (*harness, fake.clone() as Arc<dyn Adapter>))
        .collect();

    TestServer::start_config(
        root,
        Adapters::new(entries).unwrap(),
        barriers,
        Vec::new(),
        None,
        RECONCILE_TIMEOUT,
        Launch::with_agent_cli(agent_cli),
    )
}

pub fn fake(harness: Harness) -> (Harness, Arc<FakeAdapter>) {
    (harness, FakeAdapter::new(Barriers::new()))
}

pub async fn list(client: &Client, refresh: bool) -> AgentCliList {
    list_at(client, &format!("/v1/agents?refresh={refresh}")).await
}

pub async fn list_latest(client: &Client, refresh: bool) -> AgentCliList {
    list_at(client, &format!("/v1/agents?refresh={refresh}&latest=true")).await
}

async fn list_at(client: &Client, path: &str) -> AgentCliList {
    let reply = client.get(path).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

pub fn view(list: &AgentCliList, harness: Harness) -> &AgentCliView {
    list.agents
        .iter()
        .find(|agent| agent.harness == harness)
        .unwrap()
}

pub async fn new_chat(client: &Client, harness: &str) -> ConversationId {
    let id = ConversationId::new_v7();
    let reply = client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": id, "harness": harness }),
        )
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

pub async fn current_update(client: &Client, harness: &str) -> AgentUpdateView {
    let reply = client.get(&format!("/v1/agents/{harness}/update")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

pub async fn finished_update(client: &Client, harness: &str) -> AgentUpdateView {
    let deadline = Instant::now() + Duration::from_secs(40);

    loop {
        let update = current_update(client, harness).await;

        if update.outcome != UpdateOutcome::Running {
            return update;
        }

        assert!(Instant::now() < deadline, "the update never finished");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

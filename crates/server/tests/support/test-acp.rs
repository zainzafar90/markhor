use std::path::{Path, PathBuf};

use markhor_contract::block::BlockKind;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::write::ConversationCreatedReply;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::binary::{Binary, markhor_cli, spawn_markhor_with};
use crate::support::client::Client;
use crate::support::flow::{journal, of_type, page};

pub fn fake_agent() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../adapter-acp/tests/fixtures/fake-acp-agent.py")
}

pub struct AcpWorld {
    pub data: TempDir,
    pub root: TempDir,
    pub work: PathBuf,
    pub server: Binary,
}

impl AcpWorld {
    pub async fn start(scenario: Value) -> Self {
        let (data, root, work) = prepare(scenario).await;
        let server = spawn_markhor_with(data.path(), &["--harness", "fake"], &[]).await;

        Self {
            data,
            root,
            work,
            server,
        }
    }

    /* home is the work root */
    pub async fn start_with_home(scenario: Value) -> Self {
        let (data, root, work) = prepare(scenario).await;
        let envs = [("HOME", root.path())];
        let server = spawn_markhor_with(data.path(), &["--harness", "fake"], &envs).await;

        Self {
            data,
            root,
            work,
            server,
        }
    }

    pub fn client(&self) -> Client {
        self.server.client.clone()
    }

    pub async fn chat(&self, extra: Value) -> ConversationId {
        let id = ConversationId::new_v7();
        let mut body = json!({
            "conversation_id": id, "harness": "acp", "acp_agent": "hermes",
            "cwd": self.work.to_str().unwrap(),
        });

        for (key, value) in extra.as_object().unwrap() {
            body[key] = value.clone();
        }

        let reply = self.client().post("/v1/conversations", &body).await;

        assert_eq!(reply.status, 201, "{}", reply.body);

        let created: ConversationCreatedReply = reply.json();

        assert_eq!(created.conversation_id, id);

        id
    }

    pub fn received(&self) -> Vec<Value> {
        std::fs::read_to_string(self.root.path().join("received.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn methods(&self) -> Vec<String> {
        self.received()
            .iter()
            .filter_map(|message| message["method"].as_str().map(str::to_owned))
            .collect()
    }
}

async fn prepare(mut scenario: Value) -> (TempDir, TempDir, PathBuf) {
    let data = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("work");

    std::fs::create_dir(&work).unwrap();
    /* named hermes: the only agent with verified modes */
    if scenario.get("modes").is_none() {
        scenario["modes"] = json!({
            "current": "default",
            "available": ["default", "accept_edits", "dont_ask"],
        });
    }

    scenario["log"] = json!(root.path().join("received.jsonl"));
    scenario["info"] = json!(root.path().join("info.json"));

    let path = root.path().join("scenario.json");

    std::fs::write(&path, scenario.to_string()).unwrap();
    add_agent(data.path(), &fake_agent(), &path).await;

    (data, root, work)
}

async fn add_agent(data: &Path, script: &Path, scenario: &Path) {
    let output = markhor_cli(&[
        "acp".as_ref(),
        "add".as_ref(),
        "hermes".as_ref(),
        "--label".as_ref(),
        "Fake".as_ref(),
        "--command".as_ref(),
        script.as_os_str(),
        "--arg".as_ref(),
        scenario.as_os_str(),
        "--data-dir".as_ref(),
        data.as_os_str(),
    ])
    .await;

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/* pages list newest first */
pub async fn assistant_text(client: &Client, chat: ConversationId) -> Vec<String> {
    let mut texts: Vec<String> = page(client, chat)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::AssistantText { text } => Some(text),
            _ => None,
        })
        .collect();

    texts.reverse();
    texts
}

pub async fn running_run_id(client: &Client, command: CommandId) -> String {
    let events = journal(client).await;

    of_type(&events, "run.started")
        .into_iter()
        .find(|event| event.command_id == Some(command))
        .and_then(|event| event.run_id)
        .map(|run| run.to_string())
        .unwrap()
}

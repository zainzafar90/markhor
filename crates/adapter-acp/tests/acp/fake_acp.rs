use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::time::timeout;
use zenro_adapter_acp::{AcpAdapter, AcpAgentSpec, Timeouts};
use zenro_contract::acp_agent::AcpAgentId;
use zenro_contract::adapter::{Adapter, AdapterEvent, TurnHandle, TurnRequest};
use zenro_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use zenro_contract::chat_settings::Subagents;
use zenro_contract::ids::{ConversationId, NativeSessionId, RunId};

pub struct FakeAcp {
    pub root: TempDir,
    pub cwd: PathBuf,
    log: PathBuf,
    scenario: PathBuf,
}

pub fn agent_script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-acp-agent.py")
}

pub fn fast() -> Timeouts {
    Timeouts {
        initialize: Duration::from_secs(10),
        session_new: Duration::from_secs(10),
        session_load: Duration::from_secs(10),
        set_model: Duration::from_secs(10),
        silence: Duration::from_secs(600),
        cancel_grace: Duration::from_secs(2),
        exit_grace: Duration::from_secs(2),
        kill_grace: Duration::from_secs(2),
        probe_settle: Duration::from_millis(500),
    }
}

impl FakeAcp {
    pub fn new(mut scenario: Value) -> Self {
        let root = TempDir::new().unwrap();
        let cwd = root.path().join("work");
        let log = root.path().join("received.jsonl");

        std::fs::create_dir(&cwd).unwrap();
        /* Hermes's own modes: the only agent whose meanings are verified */
        if scenario.get("modes").is_none() {
            scenario["modes"] = json!({
                "current": "default",
                "available": ["default", "accept_edits", "dont_ask"],
            });
        }

        scenario["log"] = json!(log);
        scenario["info"] = json!(root.path().join("info.json"));
        scenario["saved"] = json!(root.path().join("saved"));

        let path = root.path().join("scenario.json");

        std::fs::write(&path, scenario.to_string()).unwrap();
        std::os::unix::fs::symlink(agent_script(), root.path().join("hermes")).unwrap();

        Self {
            root,
            cwd,
            log,
            scenario: path,
        }
    }

    /* named hermes, so its modes count as verified */
    pub fn spec(&self) -> AcpAgentSpec {
        AcpAgentSpec {
            command: self.root.path().join("hermes"),
            ..self.unverified_spec()
        }
    }

    pub fn unverified_spec(&self) -> AcpAgentSpec {
        AcpAgentSpec {
            id: AcpAgentId::parse("fake").unwrap(),
            label: "Fake".to_owned(),
            command: agent_script(),
            args: vec![self.scenario.display().to_string()],
            env_allow: Vec::new(),
        }
    }

    pub fn adapter(&self) -> AcpAdapter {
        AcpAdapter::new(self.spec(), fast()).unwrap()
    }

    pub fn unverified_adapter(&self) -> AcpAdapter {
        AcpAdapter::new(self.unverified_spec(), fast()).unwrap()
    }

    pub fn request(&self, text: &str) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: ConversationId::new_v7(),
            cwd: self.cwd.display().to_string(),
            text: text.to_owned(),
            images: Vec::new(),
            model: None,
            native_session_id: NativeSessionId("zenro-generated".to_owned()),
            resume: false,
            references: Vec::new(),
            subagents: Subagents::Off,
            controls: TurnControls {
                permission_mode: PermissionMode::Ask,
                plan: PlanMode::Off,
                effort: None,
            },
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
        }
    }

    pub fn resumed(&self, text: &str, session: &str) -> TurnRequest {
        TurnRequest {
            resume: true,
            native_session_id: NativeSessionId(session.to_owned()),
            ..self.request(text)
        }
    }

    pub fn received(&self) -> Vec<Value> {
        std::fs::read_to_string(&self.log)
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

    pub fn info(&self) -> Value {
        let text = std::fs::read_to_string(self.root.path().join("info.json")).unwrap();

        serde_json::from_str(&text).unwrap()
    }

    pub fn saved(&self) -> bool {
        self.root.path().join("saved").exists()
    }
}

/* the adapter must outlive the turn */
pub fn start(fake: &FakeAcp, request: TurnRequest) -> (AcpAdapter, TurnHandle) {
    let adapter = fake.adapter();
    let handle = adapter.start_turn(request).unwrap();

    (adapter, handle)
}

pub async fn run_to_end(handle: &mut TurnHandle) -> Vec<AdapterEvent> {
    timeout(Duration::from_secs(20), collect(handle))
        .await
        .unwrap()
}

pub async fn collect(handle: &mut TurnHandle) -> Vec<AdapterEvent> {
    let mut events = Vec::new();

    while let Some(event) = handle.events.recv().await {
        let ended = matches!(event, AdapterEvent::Ended { .. });

        events.push(event);

        if ended {
            break;
        }
    }

    events
}

pub fn ended(events: &[AdapterEvent]) -> (zenro_contract::adapter::TurnEndStatus, Option<String>) {
    match events.last() {
        Some(AdapterEvent::Ended { status, error }) => (*status, error.clone()),
        other => panic!("turn did not end: {other:?}"),
    }
}

pub fn text_of(events: &[AdapterEvent]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::TextDelta(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

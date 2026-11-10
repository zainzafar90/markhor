use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_adapter_opencode::{OpenCodeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnHandle, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use serde_json::{Value, json};
use tempfile::TempDir;

pub use crate::process_gone::{group_gone, process_gone};

pub struct FakeOpenCode {
    _root: TempDir,
    pub binary: PathBuf,
    pub log: PathBuf,
    pub cwd: PathBuf,
}

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub fn fake(scenario: &str) -> FakeOpenCode {
    fake_with(scenario, json!({}))
}

/* the fake reads its script from its cwd */
pub fn fake_with(scenario: &str, extra: Value) -> FakeOpenCode {
    let root = TempDir::new().unwrap();
    let log = root.path().join("log");
    let cwd = root.path().join("work");

    std::fs::create_dir(&log).unwrap();
    std::fs::create_dir(&cwd).unwrap();

    let mut config = json!({
        "log": log,
        "scenario": fixtures().join("scenarios").join(format!("{scenario}.json")),
    });

    if let (Some(config), Some(extra)) = (config.as_object_mut(), extra.as_object()) {
        config.extend(extra.clone());
    }

    std::fs::write(cwd.join("fake-opencode.json"), config.to_string()).unwrap();

    FakeOpenCode {
        _root: root,
        binary: fixtures().join("fake-opencode.py"),
        log,
        cwd,
    }
}

impl FakeOpenCode {
    pub fn adapter(&self, timeouts: Timeouts) -> OpenCodeAdapter {
        OpenCodeAdapter::new(Some(self.binary.clone()), timeouts)
    }

    pub fn start(&self, timeouts: Timeouts, request: TurnRequest) -> (OpenCodeAdapter, TurnHandle) {
        let adapter = self.adapter(timeouts);
        let handle = adapter.start_turn(request).unwrap();

        (adapter, handle)
    }

    pub fn request(&self) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: ConversationId::new_v7(),
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
            cwd: self.cwd.display().to_string(),
            text: "Say hello".to_owned(),
            images: Vec::new(),
            model: None,
            native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
            resume: false,
            references: Vec::new(),
            subagents: Subagents::On,
            controls: TurnControls {
                permission_mode: PermissionMode::Ask,
                plan: PlanMode::Off,
                effort: None,
                options: Default::default(),
            },
        }
    }

    pub fn logged(&self, name: &str) -> String {
        std::fs::read_to_string(self.log.join(name)).unwrap()
    }

    pub fn logged_pid(&self, name: &str) -> i32 {
        self.logged(name).trim().parse().unwrap()
    }

    pub fn requests(&self) -> Vec<Value> {
        self.logged("requests.jsonl")
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn calls(&self, method: &str, path: &str) -> Vec<Value> {
        self.requests()
            .into_iter()
            .filter(|request| request["method"] == method && request["path"] == path)
            .collect()
    }
}

pub fn fast_timeouts() -> Timeouts {
    Timeouts {
        start: Duration::from_secs(10),
        request: Duration::from_secs(5),
        silence: Duration::from_secs(5),
        interrupt_grace: Duration::from_millis(500),
        steer_hold: Duration::from_secs(3),
        quiet: Duration::from_secs(1),
        server_idle: Duration::from_secs(30),
    }
}

pub async fn next_event(handle: &mut TurnHandle) -> Option<AdapterEvent> {
    tokio::time::timeout(Duration::from_secs(20), handle.events.recv())
        .await
        .expect("adapter event timed out")
}

pub async fn collect(handle: &mut TurnHandle) -> Vec<AdapterEvent> {
    let mut events = Vec::new();

    while let Some(event) = next_event(handle).await {
        events.push(event);
    }

    events
}

pub async fn wait_for_text(handle: &mut TurnHandle) {
    loop {
        match next_event(handle).await {
            Some(AdapterEvent::TextDelta(_)) => return,
            Some(_) => continue,
            None => panic!("turn ended before any text"),
        }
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

pub fn session_of(events: &[AdapterEvent]) -> String {
    match &events[0] {
        AdapterEvent::SessionStarted {
            native_session_id, ..
        } => native_session_id.0.clone(),
        other => panic!("first event is not SessionStarted: {other:?}"),
    }
}

pub fn ended(events: &[AdapterEvent]) -> &AdapterEvent {
    let last = events.last().expect("no events");
    let count = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::Ended { .. }))
        .count();

    assert_eq!(count, 1, "exactly one Ended expected: {events:?}");
    assert!(
        matches!(last, AdapterEvent::Ended { .. }),
        "Ended is not last"
    );

    last
}

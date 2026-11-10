use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_adapter_codex::{CodexAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnHandle, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{NativeSessionId, RunId};
use serde_json::Value;
use tempfile::TempDir;

pub const FAKE_THREAD: &str = "019a0000-0000-7000-8000-00000000c0de";

pub struct FakeCodex {
    _root: TempDir,
    pub binary: PathBuf,
    pub log: PathBuf,
    pub cwd: PathBuf,
}

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub fn fake(mode: &str, frames: &str) -> FakeCodex {
    fake_with(mode, &fixtures().join("frames").join(frames))
}

/* {{id}} stands in for the request id */
pub fn fake_history(reply: &Value) -> FakeCodex {
    let fake = fake_with("history", Path::new("reply.jsonl"));
    let line = reply.to_string().replace("\"{{id}}\"", "{{id}}") + "\n";

    std::fs::write(fake.cwd.join("reply.jsonl"), line).unwrap();
    fake
}

fn fake_with(mode: &str, frames: &Path) -> FakeCodex {
    let root = TempDir::new().unwrap();
    let log = root.path().join("log");
    let cwd = root.path().join("work");

    std::fs::create_dir(&log).unwrap();
    std::fs::create_dir(&cwd).unwrap();

    /* fresh executables start slowly on macOS */
    let env = format!(
        "FAKE_CODEX_LOG_DIR='{}'\nFAKE_CODEX_MODE='{mode}'\nFAKE_CODEX_FRAMES='{}'\n",
        log.display(),
        frames.display(),
    );

    std::fs::write(cwd.join("fake-codex.env"), env).unwrap();

    FakeCodex {
        _root: root,
        binary: fixtures().join("fake-codex.sh"),
        log,
        cwd,
    }
}

impl FakeCodex {
    pub fn adapter(&self, timeouts: Timeouts) -> CodexAdapter {
        CodexAdapter::new(Some(self.binary.clone()), timeouts)
    }

    pub fn start(&self, timeouts: Timeouts, request: TurnRequest) -> (CodexAdapter, TurnHandle) {
        let adapter = self.adapter(timeouts);
        let handle = adapter.start_turn(request).unwrap();

        (adapter, handle)
    }

    pub fn request(&self, resume: bool, model: Option<&str>) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: markhor_contract::ids::ConversationId::new_v7(),
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
            cwd: self.cwd.display().to_string(),
            text: "Say hello".to_owned(),
            images: Vec::new(),
            model: model.map(str::to_owned),
            native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
            resume,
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

    /* one NAME='value' line for the fake to source */
    pub fn set_env(&self, name: &str, value: &str) {
        let path = self.cwd.join("fake-codex.env");
        let mut env = std::fs::read_to_string(&path).unwrap();

        env.push_str(&format!("{name}='{value}'\n"));
        std::fs::write(path, env).unwrap();
    }

    pub fn logged_pid(&self, name: &str) -> i32 {
        self.logged(name).trim().parse().unwrap()
    }

    pub fn sent(&self) -> Vec<Value> {
        self.logged("stdin")
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|sent| sent["method"] != "mcpServerStatus/list")
            .collect()
    }
}

pub fn fast_timeouts() -> Timeouts {
    Timeouts {
        handshake: Duration::from_secs(5),
        silence: Duration::from_secs(5),
        interrupt_grace: Duration::from_millis(300),
        kill_grace: Duration::from_millis(300),
        reconcile: Duration::from_secs(5),
        ..Timeouts::default()
    }
}

pub async fn next_event(handle: &mut TurnHandle) -> Option<AdapterEvent> {
    tokio::time::timeout(Duration::from_secs(15), handle.events.recv())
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

/* text arrives only after turn/start's reply */
pub async fn wait_for_text(handle: &mut TurnHandle) {
    loop {
        match next_event(handle).await {
            Some(AdapterEvent::TextDelta(_)) => return,
            Some(_) => continue,
            None => panic!("turn ended before any text"),
        }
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

/* zombies count until reaped, so poll */
async fn gone(check: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);

    while Instant::now() < deadline {
        if check() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

pub async fn group_gone(group: i32) -> bool {
    gone(|| unsafe { libc::killpg(group, 0) } != 0).await
}

pub async fn process_gone(pid: i32) -> bool {
    gone(|| unsafe { libc::kill(pid, 0) } != 0).await
}

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_adapter_claude::{ClaudeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnHandle, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{NativeSessionId, RunId};
use tempfile::TempDir;

pub struct FakeClaude {
    _root: TempDir,
    pub binary: PathBuf,
    pub log: PathBuf,
    pub cwd: PathBuf,
    pub config: PathBuf,
}

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub fn fake(mode: &str, frames: &str) -> FakeClaude {
    let root = TempDir::new().unwrap();
    let log = root.path().join("log");
    let cwd = root.path().join("work");
    let config = root.path().join("claude-config");

    std::fs::create_dir(&log).unwrap();
    std::fs::create_dir(&cwd).unwrap();
    std::fs::create_dir(&config).unwrap();

    /* fresh executables start slowly on macOS */
    let env = format!(
        "FAKE_CLAUDE_LOG_DIR='{}'\nFAKE_CLAUDE_MODE='{mode}'\nFAKE_CLAUDE_FRAMES='{}'\n",
        log.display(),
        fixtures().join("frames").join(frames).display(),
    );

    std::fs::write(cwd.join("fake-claude.env"), env).unwrap();

    FakeClaude {
        _root: root,
        binary: fixtures().join("fake-claude.sh"),
        log,
        cwd,
        config,
    }
}

impl FakeClaude {
    pub fn adapter(&self, timeouts: Timeouts) -> ClaudeAdapter {
        ClaudeAdapter::new(Some(self.binary.clone()), timeouts)
            .with_config_root(self.config.clone())
    }

    pub fn start(&self, timeouts: Timeouts, request: TurnRequest) -> (ClaudeAdapter, TurnHandle) {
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

    /* one more KEY='value' line for the script */
    pub fn env(&self, key: &str, value: &str) {
        use std::io::Write;

        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(self.cwd.join("fake-claude.env"))
            .unwrap();

        writeln!(file, "{key}='{value}'").unwrap();
    }

    pub fn logged(&self, name: &str) -> String {
        std::fs::read_to_string(self.log.join(name)).unwrap()
    }

    pub fn logged_pid(&self, name: &str) -> i32 {
        self.logged(name).trim().parse().unwrap()
    }
}

pub fn fast_timeouts() -> Timeouts {
    Timeouts {
        init: Duration::from_secs(5),
        silence: Duration::from_secs(5),
        interrupt_grace: Duration::from_millis(300),
        kill_grace: Duration::from_millis(300),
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

pub async fn wait_for_session(handle: &mut TurnHandle) {
    loop {
        match next_event(handle).await {
            Some(AdapterEvent::SessionStarted { .. }) => return,
            Some(_) => continue,
            None => panic!("turn ended before SessionStarted"),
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

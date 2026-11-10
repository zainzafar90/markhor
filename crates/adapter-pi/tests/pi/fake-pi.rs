use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_adapter_pi::{PiAdapter, PiDirs, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnHandle, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{NativeSessionId, RunId};
use serde_json::Value;
use tempfile::TempDir;

pub struct FakePi {
    pub root: TempDir,
    pub binary: PathBuf,
    pub log: PathBuf,
    pub cwd: PathBuf,
    pub agent: PathBuf,
}

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub fn fake(mode: &str, frames: &str) -> FakePi {
    fake_with(mode, frames, None)
}

/* the sessionFile get_state reports */
pub fn fake_with(mode: &str, frames: &str, session_file: Option<&Path>) -> FakePi {
    let root = TempDir::new().unwrap();
    let log = root.path().join("log");
    let cwd = root.path().join("work");
    let agent = root.path().join("agent");

    for dir in [&log, &cwd, &agent] {
        std::fs::create_dir(dir).unwrap();
    }

    let file = session_file.map(|file| file.display().to_string());
    let env = format!(
        "FAKE_PI_LOG_DIR='{}'\nFAKE_PI_MODE='{mode}'\nFAKE_PI_FRAMES='{}'\nFAKE_PI_SESSION_FILE='{}'\n",
        log.display(),
        fixtures().join("frames").join(frames).display(),
        file.unwrap_or_default(),
    );

    std::fs::write(cwd.join("fake-pi.env"), env).unwrap();

    FakePi {
        root,
        binary: fixtures().join("fake-pi.sh"),
        log,
        cwd,
        agent,
    }
}

impl FakePi {
    pub fn adapter(&self, timeouts: Timeouts) -> PiAdapter {
        let dirs = PiDirs::new(Some(self.agent.clone().into()), None, None);

        PiAdapter::new(Some(self.binary.clone()), timeouts, dirs)
    }

    pub fn start(&self, timeouts: Timeouts, request: TurnRequest) -> (PiAdapter, TurnHandle) {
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
                permission_mode: PermissionMode::FullAccess,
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

    pub fn args(&self) -> Vec<String> {
        self.logged("args").lines().map(str::to_owned).collect()
    }

    pub fn sent(&self) -> Vec<Value> {
        self.logged("stdin")
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /* the first prompt, then each steer */
    pub fn prompts(&self) -> Vec<Value> {
        let sent = self.sent();

        sent.into_iter()
            .filter(|line| line["type"] == "prompt" || line["type"] == "steer")
            .collect()
    }
}

pub fn fast_timeouts() -> Timeouts {
    Timeouts {
        handshake: Duration::from_secs(5),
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

pub async fn wait_for(handle: &mut TurnHandle, wanted: fn(&AdapterEvent) -> bool) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event) if wanted(&event) => return event,
            Some(_) => continue,
            None => panic!("turn ended early"),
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

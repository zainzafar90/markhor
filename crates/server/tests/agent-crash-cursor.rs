#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_contract::command::CommandStatus;
use tempfile::TempDir;

use support::agent_crash::{
    AgentCrash, AgentRun, adapter_fixture, assert_settled, crash_agent, recovered_text,
};

const PROMPT: &str = "Say hello";

/* the fake cursor-agent; never the real one */
struct Rig {
    root: TempDir,
    data: TempDir,
}

impl Rig {
    fn new() -> Self {
        let rig = Self {
            root: TempDir::new().unwrap(),
            data: TempDir::new().unwrap(),
        };

        for dir in ["work", "log"] {
            std::fs::create_dir_all(rig.path(dir)).unwrap();
        }

        let env = format!(
            "FAKE_CURSOR_LOG_DIR='{}'\nFAKE_CURSOR_MODE='stubborn'\nFAKE_CURSOR_FRAMES='{}'\n",
            rig.path("log").display(),
            adapter_fixture("adapter-cursor", "frames/mid-turn.jsonl").display(),
        );

        std::fs::write(rig.path("work/fake-cursor.env"), env).unwrap();

        rig
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn run(&self) -> AgentRun<'_> {
        AgentRun {
            data: self.data.path(),
            harness: "cursor",
            env: (
                "MARKHOR_CURSOR_BIN",
                adapter_fixture("adapter-cursor", "fake-cursor.sh"),
            ),
            extra_env: None,
            cwd: self.path("work"),
            prompt: PROMPT,
            confirmed: true,
        }
    }
}

async fn crashed(rig: &Rig) -> AgentCrash {
    crash_agent(&rig.run(), || {}).await
}

/* cursor keeps no history this adapter can read, so the outcome stays unknown */
#[tokio::test]
async fn cursor_kill_9_mid_turn_stops_the_group_and_leaves_the_outcome_unknown() {
    let rig = Rig::new();
    let crash = crashed(&rig).await;
    let evidence = assert_settled(&crash, CommandStatus::DispatchUnknown, "unknown", 1).await;

    assert!(!evidence.is_empty());
    assert_eq!(recovered_text(&crash).await, None);

    let args = std::fs::read_to_string(rig.path("log/args")).unwrap();

    assert!(args.lines().any(|line| line == "--output-format"), "{args}");
    assert_eq!(
        std::fs::read_to_string(rig.path("log/prompt")).unwrap(),
        PROMPT,
        "the fake got one prompt"
    );
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use markhor_contract::command::CommandStatus;
use markhor_contract::event::RunEndStatus;
use serde_json::{Value, json};
use tempfile::TempDir;

use support::agent_crash::{
    AgentCrash, AgentRun, adapter_fixture, assert_settled, crash_agent, read_lines, recovered_text,
    run_end,
};
use support::recovery::database;

const PROMPT: &str = "Say hello";

/* the fake pi script; never the real one */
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

        for dir in ["work", "log", "sessions"] {
            std::fs::create_dir_all(rig.path(dir)).unwrap();
        }

        let env = format!(
            "FAKE_PI_LOG_DIR='{}'\nFAKE_PI_MODE='stubborn'\nFAKE_PI_FRAMES='{}'\n",
            rig.path("log").display(),
            adapter_fixture("adapter-pi", "frames/mid-turn.jsonl").display(),
        );

        std::fs::write(rig.path("work/fake-pi.env"), env).unwrap();

        rig
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn run(&self) -> AgentRun<'_> {
        AgentRun {
            data: self.data.path(),
            harness: "pi",
            env: (
                "MARKHOR_PI_BIN",
                adapter_fixture("adapter-pi", "fake-pi.sh"),
            ),
            extra_env: Some(("PI_CODING_AGENT_SESSION_DIR", self.path("sessions"))),
            cwd: self.path("work"),
            prompt: PROMPT,
            confirmed: true,
        }
    }

    fn session(&self) -> String {
        let args = std::fs::read_to_string(self.path("log/args")).unwrap();
        let mut lines = args.lines();

        lines.find(|line| *line == "--session-id").unwrap();
        lines.next().unwrap().to_owned()
    }

    /* synthetic pi history; each turn offset from dispatch */
    fn write_history(&self, data: &Path, turns: &[Turn]) {
        let session = self.session();
        let mut lines = vec![json!({ "type": "session", "version": 3, "id": session }).to_string()];

        for turn in turns {
            let at = shifted(data, turn.offset);
            let entry = |message: Value| {
                json!({ "type": "message", "timestamp": at, "message": message }).to_string()
            };

            lines.push(entry(
                json!({ "role": "user", "content": [{ "type": "text", "text": turn.said }] }),
            ));

            if turn.answered {
                lines.push(entry(json!({
                    "role": "assistant", "stopReason": "stop",
                    "content": [{ "type": "text", "text": "Recovered answer" }],
                })));
            }
        }
        let file = self.path(&format!(
            "sessions/2026-10-25T10-00-00-000Z_{session}.jsonl"
        ));

        std::fs::write(file, lines.join("\n") + "\n").unwrap();
    }

    fn prompts_received(&self) -> usize {
        read_lines(&self.path("log/stdin"))
            .iter()
            .filter(|line| line["type"] == "prompt")
            .count()
    }
}

struct Turn<'a> {
    /* SQLite time modifier from dispatch */
    offset: &'a str,
    said: &'a str,
    answered: bool,
}

const fn turn<'a>(offset: &'a str, said: &'a str, answered: bool) -> Turn<'a> {
    Turn {
        offset,
        said,
        answered,
    }
}

fn shifted(data: &Path, offset: &str) -> String {
    database(data)
        .query_row(
            "SELECT strftime('%Y-%m-%dT%H:%M:%fZ', dispatched_at, ?1) FROM run_dispatches",
            [offset],
            |row| row.get(0),
        )
        .unwrap()
}

async fn crash_with_history(rig: &Rig, turns: &[Turn<'_>]) -> AgentCrash {
    crash_agent(&rig.run(), || rig.write_history(rig.data.path(), turns)).await
}

#[tokio::test]
async fn pi_kill_9_with_a_finished_turn_recovers_it() {
    let rig = Rig::new();
    let crash = crash_with_history(&rig, &[turn("+0 seconds", PROMPT, true)]).await;
    let evidence = assert_settled(&crash, CommandStatus::Completed, "completed", 1).await;

    assert_eq!(evidence, "prompt found, pi finished the turn");
    assert_eq!(
        recovered_text(&crash).await.as_deref(),
        Some("Recovered answer")
    );
    assert_eq!(run_end(&crash).await, Some((RunEndStatus::Completed, None)));
    assert_eq!(rig.prompts_received(), 1, "the fake got one prompt");
}

#[tokio::test]
async fn pi_kill_9_with_no_prompt_saved_is_not_started() {
    let rig = Rig::new();
    let crash = crash_with_history(&rig, &[]).await;
    let evidence = assert_settled(&crash, CommandStatus::Failed, "not_started", 1).await;

    assert_eq!(evidence, "prompt not found in pi's history");
    assert_eq!(
        run_end(&crash).await,
        Some((
            RunEndStatus::Failed,
            Some("never reached the agent (checked its history)".to_owned())
        ))
    );
    assert_eq!(recovered_text(&crash).await, None);
    assert_eq!(rig.prompts_received(), 1, "the fake got one prompt");
}

#[tokio::test]
async fn pi_kill_9_after_an_extension_rewords_the_prompt_stays_unknown() {
    let rig = Rig::new();
    let crash = crash_with_history(&rig, &[turn("+0 seconds", "Something else", true)]).await;
    let evidence = assert_settled(&crash, CommandStatus::DispatchUnknown, "unknown", 1).await;

    assert_eq!(evidence, "pi saved a different prompt since dispatch");
    assert_eq!(recovered_text(&crash).await, None);
    assert_eq!(rig.prompts_received(), 1, "the fake got one prompt");
}

#[tokio::test]
async fn pi_kill_9_never_credits_an_earlier_same_text_turn() {
    let rig = Rig::new();
    let earlier = turn("-1 seconds", PROMPT, true);
    let reworded = turn("+0 seconds", "continue Say hello", false);
    let crash = crash_with_history(&rig, &[earlier, reworded]).await;
    let evidence = assert_settled(&crash, CommandStatus::DispatchUnknown, "unknown", 1).await;

    assert_eq!(evidence, "pi saved a different prompt since dispatch");
    assert_eq!(recovered_text(&crash).await, None);
}

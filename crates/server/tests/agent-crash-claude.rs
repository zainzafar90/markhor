#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use zenro_contract::command::CommandStatus;
use zenro_contract::event::RunEndStatus;

use support::agent_crash::{
    AgentCrash, AgentRun, adapter_fixture, assert_settled, crash_agent, dispatched_at, read_lines,
    recovered_text, run_end,
};
use support::recovery::database;

const PROMPT: &str = "Say hello";

/* the fake claude script; never the real one */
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

        for dir in ["work", "log", "config/projects/x"] {
            std::fs::create_dir_all(rig.path(dir)).unwrap();
        }

        let env = format!(
            "FAKE_CLAUDE_LOG_DIR='{}'\nFAKE_CLAUDE_MODE='stubborn'\nFAKE_CLAUDE_FRAMES='{}'\n",
            rig.path("log").display(),
            adapter_fixture("adapter-claude", "frames/mid-stream.jsonl").display(),
        );

        std::fs::write(rig.path("work/fake-claude.env"), env).unwrap();

        rig
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn run(&self) -> AgentRun<'_> {
        AgentRun {
            data: self.data.path(),
            harness: "claude",
            env: (
                "ZENRO_CLAUDE_BIN",
                adapter_fixture("adapter-claude", "fake-claude.sh"),
            ),
            extra_env: Some(("CLAUDE_CONFIG_DIR", self.path("config"))),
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

    /* synthetic native history, timed at dispatch */
    fn write_history(&self, data: &Path, said: &str, uuid: Option<String>) {
        let at = dispatched_at(data);
        let entry = |kind: &str, message: Value| {
            json!({ "type": kind, "message": message, "isSidechain": false, "timestamp": at,
                "uuid": uuid })
            .to_string()
        };
        let user = entry("user", json!({ "role": "user", "content": said }));
        let reply = entry(
            "assistant",
            json!({
                "role": "assistant",
                "content": [{ "type": "text", "text": "Recovered answer" }],
                "stop_reason": "end_turn",
            }),
        );
        let file = self.path(&format!("config/projects/x/{}.jsonl", self.session()));

        std::fs::write(file, format!("{user}\n{reply}\n")).unwrap();
    }

    fn prompts_received(&self) -> usize {
        read_lines(&self.path("log/stdin"))
            .iter()
            .filter(|line| line.to_string().contains(PROMPT))
            .count()
    }
}

async fn crash_with_history(rig: &Rig, said: &str) -> AgentCrash {
    crash_agent(&rig.run(), || {
        rig.write_history(rig.data.path(), said, None)
    })
    .await
}

fn dispatched_run(data: &Path) -> String {
    database(data)
        .query_row("SELECT run_id FROM run_dispatches", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn claude_kill_9_with_a_finished_turn_recovers_it() {
    let rig = Rig::new();
    let crash = crash_with_history(&rig, PROMPT).await;
    let evidence = assert_settled(&crash, CommandStatus::Completed, "completed", 1).await;

    assert_eq!(evidence, "prompt found, Claude finished the turn");
    assert_eq!(
        recovered_text(&crash).await.as_deref(),
        Some("Recovered answer")
    );
    assert_eq!(run_end(&crash).await, Some((RunEndStatus::Completed, None)));
    assert_eq!(rig.prompts_received(), 1, "the fake got one prompt");
}

#[tokio::test]
async fn claude_kill_9_without_the_prompt_is_not_started() {
    let rig = Rig::new();
    let crash = crash_with_history(&rig, "Something else").await;
    let evidence = assert_settled(&crash, CommandStatus::Failed, "not_started", 1).await;

    assert_eq!(evidence, "prompt not found in Claude's history");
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
async fn claude_kill_9_finds_the_turn_by_its_uuid_when_the_stored_text_differs() {
    let rig = Rig::new();
    let data = rig.data.path();
    let crash = crash_agent(&rig.run(), || {
        rig.write_history(
            data,
            "Reference lines\n\nSay hello",
            Some(dispatched_run(data)),
        );
    })
    .await;
    let evidence = assert_settled(&crash, CommandStatus::Completed, "completed", 1).await;

    assert_eq!(evidence, "prompt found, Claude finished the turn");
    assert_eq!(rig.prompts_received(), 1, "nothing re-sent");
}

#[tokio::test]
async fn claude_kill_9_in_an_unfinished_turn_keeps_the_text_it_wrote() {
    let rig = Rig::new();
    let data = rig.data.path();
    let crash = crash_agent(&rig.run(), || {
        let at = dispatched_at(data);
        let entry = |kind: &str, message: Value| {
            json!({ "type": kind, "message": message, "isSidechain": false, "timestamp": at })
                .to_string()
        };
        let user = entry("user", json!({ "role": "user", "content": PROMPT }));
        let partial = entry(
            "assistant",
            json!({
                "role": "assistant",
                "content": [
                    { "type": "text", "text": "Half way there" },
                    { "type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {} }
                ],
                "stop_reason": "tool_use",
            }),
        );
        let file = rig.path(&format!("config/projects/x/{}.jsonl", rig.session()));

        std::fs::write(file, format!("{user}\n{partial}\n")).unwrap();
    })
    .await;
    let evidence = assert_settled(&crash, CommandStatus::Interrupted, "interrupted", 1).await;

    assert_eq!(evidence, "prompt found, Claude did not finish the turn");
    assert_eq!(
        recovered_text(&crash).await.as_deref(),
        Some("Half way there")
    );
    assert_eq!(
        run_end(&crash).await,
        Some((RunEndStatus::Interrupted, None))
    );
}

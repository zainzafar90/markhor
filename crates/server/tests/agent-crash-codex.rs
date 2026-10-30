#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_contract::command::CommandStatus;
use markhor_contract::event::RunEndStatus;
use serde_json::{Value, json};
use tempfile::TempDir;

use support::agent_crash::{
    AgentRun, adapter_fixture, assert_settled, crash_agent, read_lines, run_end, unix_millis,
};
use support::recovery::database;

const PROMPT: &str = "Say hello";
const FAKE_THREAD: &str = "019a0000-0000-7000-8000-00000000c0de";

/* the fake codex script; never the real one */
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

        rig.script(
            "stubborn",
            &adapter_fixture("adapter-codex", "frames/mid-turn.jsonl"),
        );

        rig
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn script(&self, mode: &str, frames: &std::path::Path) {
        let env = format!(
            "FAKE_CODEX_LOG_DIR='{}'\nFAKE_CODEX_MODE='{mode}'\nFAKE_CODEX_FRAMES='{}'\n",
            self.path("log").display(),
            frames.display(),
        );

        std::fs::write(self.path("work/fake-codex.env"), env).unwrap();
    }

    /* history mode answers thread/read; {{id}} is its id */
    fn script_interrupted_history(&self) {
        let user = json!({
            "type": "userMessage", "id": "ours-u",
            "content": [{ "type": "text", "text": PROMPT, "text_elements": [] }],
        });

        self.script_history("interrupted", json!([user]));
    }

    fn script_history(&self, status: &str, items: Value) {
        let started = i64::try_from(unix_millis() / 1000).unwrap();
        let turn = json!({
            "id": "ours", "status": status, "startedAt": started, "error": null, "items": items,
        });
        let reply = json!({
            "id": "{{id}}",
            "result": { "thread": { "id": FAKE_THREAD, "turns": [turn] } },
        });
        let line = reply.to_string().replace("\"{{id}}\"", "{{id}}") + "\n";
        let frames = self.path("reply.jsonl");

        std::fs::write(&frames, line).unwrap();
        self.script("history", &frames);
    }

    fn run(&self) -> AgentRun<'_> {
        AgentRun {
            data: self.data.path(),
            harness: "codex",
            env: (
                "MARKHOR_CODEX_BIN",
                adapter_fixture("adapter-codex", "fake-codex.sh"),
            ),
            extra_env: None,
            cwd: self.path("work"),
            prompt: PROMPT,
            confirmed: true,
        }
    }

    fn sent(&self, method: &str) -> Vec<Value> {
        read_lines(&self.path("log/stdin"))
            .into_iter()
            .filter(|line| line["method"] == method)
            .collect()
    }
}

#[tokio::test]
async fn codex_kill_9_with_an_interrupted_turn_marks_it_interrupted() {
    let rig = Rig::new();
    let crash = crash_agent(&rig.run(), || rig.script_interrupted_history()).await;
    let evidence = assert_settled(&crash, CommandStatus::Interrupted, "interrupted", 1).await;

    assert_eq!(evidence, "codex turn ours interrupted");
    assert_eq!(
        run_end(&crash).await,
        Some((RunEndStatus::Interrupted, None))
    );
    assert_eq!(rig.sent("turn/start").len(), 1, "the fake got one prompt");

    let reads = rig.sent("thread/read");

    assert_eq!(reads.len(), 1);
    assert_eq!(
        reads[0]["params"]["threadId"], FAKE_THREAD,
        "reconcile reads the thread codex reported"
    );
    assert!(rig.sent("thread/resume").is_empty(), "never resumed");
}

#[tokio::test]
async fn codex_kill_9_finds_the_turn_by_its_client_id_when_the_text_differs() {
    let rig = Rig::new();
    let crash = crash_agent(&rig.run(), || {
        let run_id: String = database(rig.data.path())
            .query_row("SELECT run_id FROM run_dispatches", [], |row| row.get(0))
            .unwrap();
        let items = json!([
            {
                "type": "userMessage", "id": "ours-u", "clientId": run_id,
                "content": [{ "type": "text", "text": "Edited by Codex", "text_elements": [] }],
            },
            { "type": "agentMessage", "id": "ours-a", "text": "Recovered answer" },
        ]);

        rig.script_history("completed", items);
    })
    .await;
    let evidence = assert_settled(&crash, CommandStatus::Completed, "completed", 1).await;

    assert_eq!(evidence, "codex turn ours completed");
    assert_eq!(run_end(&crash).await, Some((RunEndStatus::Completed, None)));
    assert_eq!(rig.sent("turn/start").len(), 1, "the fake got one prompt");
}

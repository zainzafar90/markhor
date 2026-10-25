#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use serde_json::{Value, json};
use tempfile::TempDir;
use zenro_adapter_opencode::prompt_message_id;
use zenro_contract::command::CommandStatus;
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::RunId;

use support::agent_crash::{
    AgentRun, adapter_fixture, assert_settled, crash_agent, read_lines, recovered_text, run_end,
    unix_millis,
};
use support::recovery::database;

const PROMPT: &str = "Say hello";

/* the shared fake server; never the real opencode */
struct Rig {
    root: TempDir,
    data: TempDir,
}

impl Rig {
    /* prefix: new processes still know old sessions */
    fn new(start: Option<&str>) -> Self {
        let rig = Self {
            root: TempDir::new().unwrap(),
            data: TempDir::new().unwrap(),
        };

        for dir in ["work", "log"] {
            std::fs::create_dir_all(rig.path(dir)).unwrap();
        }

        let config = json!({
            "log": rig.path("log"),
            "scenario": rig.path("scenario.json"),
            "prefix": "ses_existing",
            "start": start,
        });

        std::fs::write(rig.path("work/fake-opencode.json"), config.to_string()).unwrap();
        rig.script(json!([]));

        rig
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /* hangs mid-turn; messages serve the history */
    fn script(&self, messages: Value) {
        let session = json!({ "sessionID": "{{session}}" });
        let step = json!({
            "sessionID": "{{session}}", "assistantMessageID": "msg_a_{{session}}",
            "model": { "providerID": "opencode", "id": "muse" },
        });
        let delta = json!({
            "sessionID": "{{session}}", "assistantMessageID": "msg_a_{{session}}",
            "ordinal": 0, "delta": "Working",
        });
        let scenario = json!({
            "events": [
                { "emit": "session.execution.started", "data": session },
                { "emit": "session.step.started", "data": step },
                { "emit": "session.text.delta", "data": delta },
                { "sleep": 60 },
            ],
            "messages": messages,
        });

        std::fs::write(self.path("scenario.json"), scenario.to_string()).unwrap();
    }

    fn script_finished_history(&self, id: &str, said: &str) {
        let at = unix_millis();

        self.script(json!([
            { "type": "user", "id": id, "time": { "created": at }, "text": said },
            {
                "type": "assistant", "id": "msg_a_{{session}}",
                "time": { "created": at + 1, "completed": at + 2 },
                "agent": "build", "model": { "providerID": "opencode", "id": "muse" },
                "content": [{ "type": "text", "text": "Recovered answer" }], "finish": "stop",
            },
            { "type": "idle", "id": "msg_idle", "time": { "created": at + 3 }, "outcome": "succeeded" },
        ]));
    }

    fn run(&self, confirmed: bool) -> AgentRun<'_> {
        AgentRun {
            data: self.data.path(),
            harness: "opencode",
            env: (
                "ZENRO_OPENCODE_BIN",
                adapter_fixture("adapter-opencode", "fake-opencode.py"),
            ),
            extra_env: None,
            cwd: self.path("work"),
            prompt: PROMPT,
            confirmed,
        }
    }

    fn requests(&self) -> Vec<Value> {
        read_lines(&self.path("log/requests.jsonl"))
    }

    fn prompts_received(&self) -> usize {
        self.requests()
            .iter()
            .filter(|request| {
                request["method"] == "POST"
                    && request["path"].as_str().unwrap().ends_with("/prompt")
            })
            .count()
    }
}

/* the restarted server's own fake outlives it */
impl Drop for Rig {
    fn drop(&mut self) {
        let Ok(pid) = std::fs::read_to_string(self.path("log/pid")) else {
            return;
        };

        if let Ok(pid) = pid.trim().parse::<libc::pid_t>() {
            /* SAFETY: the fake leads its own group */
            unsafe { libc::killpg(pid, libc::SIGKILL) };
        }
    }
}

#[tokio::test]
async fn opencode_kill_9_with_a_finished_turn_recovers_it() {
    let rig = Rig::new(None);
    let crash = crash_agent(&rig.run(true), || {
        rig.script_finished_history("{{user}}", PROMPT)
    })
    .await;
    let evidence = assert_settled(&crash, CommandStatus::Completed, "completed", 1).await;

    assert_eq!(evidence, "OpenCode finished the turn");
    assert_eq!(
        recovered_text(&crash).await.as_deref(),
        Some("Recovered answer")
    );
    assert_eq!(run_end(&crash).await, Some((RunEndStatus::Completed, None)));
    assert_eq!(rig.prompts_received(), 1, "the fake got one prompt");

    let history = rig
        .requests()
        .into_iter()
        .filter(|request| request["path"].as_str().unwrap().contains("/message"))
        .collect::<Vec<_>>();

    assert!(!history.is_empty(), "reconcile read the message list");
    assert!(history.iter().all(|request| request["method"] == "GET"));
}

/* the id the adapter minted from the run */
fn minted_id(data: &std::path::Path) -> String {
    let run_id: String = database(data)
        .query_row("SELECT run_id FROM run_dispatches", [], |row| row.get(0))
        .unwrap();

    prompt_message_id(RunId(uuid::Uuid::parse_str(&run_id).unwrap()))
}

#[tokio::test]
async fn opencode_kill_9_finds_the_turn_by_its_minted_id_though_the_text_differs() {
    let rig = Rig::new(None);
    let crash = crash_agent(&rig.run(true), || {
        let id = minted_id(rig.data.path());

        rig.script_finished_history(&id, "Reference (read-only): /refs\n\nSay hello")
    })
    .await;
    let evidence = assert_settled(&crash, CommandStatus::Completed, "completed", 1).await;

    assert_eq!(evidence, "OpenCode finished the turn");
    assert_eq!(run_end(&crash).await, Some((RunEndStatus::Completed, None)));
}

#[tokio::test]
async fn opencode_kill_9_before_the_session_is_reported_stays_unknown() {
    let rig = Rig::new(Some("hang"));
    let crash = crash_agent(&rig.run(false), || {}).await;
    let evidence = assert_settled(&crash, CommandStatus::DispatchUnknown, "unknown", 0).await;

    assert_eq!(evidence, "no OpenCode session id was recorded");
    assert_eq!(run_end(&crash).await, None);
    assert!(
        !rig.path("log/requests.jsonl").exists(),
        "the hung fake never got a request, so no prompt"
    );
}

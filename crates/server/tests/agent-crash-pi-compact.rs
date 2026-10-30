#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_contract::command::CommandStatus;
use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::ids::ConversationId;
use serde_json::json;
use tempfile::TempDir;

use support::agent_crash::{adapter_fixture, wait_group_gone};
use support::binary::{Binary, spawn_markhor_with};
use support::flow::{WAIT, send_new, wait_status};
use support::recovery::{database, recorded_group, wait_reconciled};

/* the fake pi script; never the real one */
struct Rig {
    root: TempDir,
    data: TempDir,
}

impl Rig {
    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /* pi reads it from the turn cwd at each spawn */
    fn script(&self, mode: &str, frames: &str) {
        let env = format!(
            "FAKE_PI_LOG_DIR='{}'\nFAKE_PI_MODE='{mode}'\nFAKE_PI_FRAMES='{}'\nFAKE_PI_SESSION_FILE='{}'\n",
            self.path("log").display(),
            adapter_fixture("adapter-pi", &format!("frames/{frames}")).display(),
            self.path("sessions/saved.jsonl").display(),
        );

        std::fs::write(self.path("work/fake-pi.env"), env).unwrap();
    }

    async fn serve(&self) -> Binary {
        let fake = adapter_fixture("adapter-pi", "fake-pi.sh");
        let sessions = self.path("sessions");
        let envs = [
            ("MARKHOR_PI_BIN", fake.as_path()),
            ("PI_CODING_AGENT_SESSION_DIR", sessions.as_path()),
        ];

        spawn_markhor_with(self.data.path(), &["--harness", "pi"], &envs).await
    }

    /* the saved file plus a compaction after dispatch */
    fn write_compaction(&self, data: &Path) {
        let session: String = database(data)
            .query_row("SELECT resume_session_id FROM conversations", [], |row| {
                row.get(0)
            })
            .unwrap();
        let at: String = database(data)
            .query_row(
                "SELECT strftime('%Y-%m-%dT%H:%M:%fZ', MAX(dispatched_at), '+1 seconds')
                 FROM run_dispatches",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let lines = [
            json!({ "type": "session", "version": 3, "id": session }).to_string(),
            json!({ "type": "compaction", "timestamp": at, "summary": "s", "tokensBefore": 9 })
                .to_string(),
        ];
        let file = self.path(&format!(
            "sessions/2026-10-25T10-00-00-000Z_{session}.jsonl"
        ));

        std::fs::write(file, lines.join("\n") + "\n").unwrap();
    }
}

async fn wait_recorded_group(data: &Path) -> u32 {
    let deadline = Instant::now() + WAIT;

    loop {
        if let Some(group) = recorded_group(data) {
            return group;
        }

        assert!(Instant::now() < deadline, "no agent group recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn pi_kill_9_mid_compact_is_completed_from_the_saved_compaction() {
    let rig = Rig {
        root: TempDir::new().unwrap(),
        data: TempDir::new().unwrap(),
    };

    for dir in ["work", "log", "sessions"] {
        std::fs::create_dir_all(rig.path(dir)).unwrap();
    }

    std::fs::write(rig.path("sessions/saved.jsonl"), "{\"type\":\"session\"}\n").unwrap();
    rig.script("crash", "text-turn.jsonl");

    let mut server = rig.serve().await;
    let client = server.client.clone();
    let chat = ConversationId::new_v7();
    let body = json!({ "conversation_id": chat, "cwd": rig.path("work").to_str().unwrap() });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    let hello = send_new(&client, chat, "Say hello").await;

    wait_status(&client, chat, hello, CommandStatus::Completed).await;
    rig.script("stall", "compact-stall.jsonl");

    let compact = send_new(&client, chat, COMPACT_COMMAND).await;
    let group = wait_recorded_group(rig.data.path()).await;

    server.child.kill().await.unwrap();
    rig.write_compaction(rig.data.path());

    let server = rig.serve().await;

    wait_group_gone(group).await;

    let reconciled = wait_reconciled(&server.client).await;

    assert_eq!(reconciled["outcome"], "completed", "{reconciled}");
    assert_eq!(
        reconciled["evidence"],
        "pi saved a compaction after dispatch"
    );
    wait_status(&server.client, chat, compact, CommandStatus::Completed).await;
}

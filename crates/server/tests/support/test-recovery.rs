use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{CHILD_DIRECTIVE, FakeAdapter, HANG_DIRECTIVE, RECONCILE_DIRECTIVE};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;

use crate::support::client::Client;
use crate::support::flow::{WAIT, journal, of_type, send_new, wait_status};
use crate::support::server::TestServer;

pub const RECOVERED_PAUSE: &str = "recovered after restart";

/* a prompt that hangs and scripts its reconcile */
pub fn hanging_prompt(outcome: &str, child: bool) -> String {
    let child = if child { CHILD_DIRECTIVE } else { "" };

    format!("{HANG_DIRECTIVE} {child} {RECONCILE_DIRECTIVE}{outcome}] work")
}

pub fn database(dir: &Path) -> Connection {
    Connection::open(dir.join("markhor.sqlite3")).unwrap()
}

pub fn recorded_group(dir: &Path) -> Option<u32> {
    database(dir)
        .query_row("SELECT process_group FROM run_processes", [], |row| {
            row.get(0)
        })
        .optional()
        .unwrap()
}

pub fn active_run_id(dir: &Path) -> String {
    database(dir)
        .query_row(
            "SELECT run_id FROM command_states WHERE status IN ('dispatching', 'running')",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

pub fn alive(pid: u32) -> bool {
    /* SAFETY: signal 0 only checks existence */
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

/* init reaps the orphan a moment later */
pub async fn wait_gone(pid: u32) {
    let deadline = Instant::now() + WAIT;

    while alive(pid) {
        assert!(Instant::now() < deadline, "process {pid} is still alive");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/* data of every run.reconciled event so far */
pub async fn reconciled(client: &Client) -> Vec<Value> {
    of_type(&journal(client).await, "run.reconciled")
        .into_iter()
        .map(|event| serde_json::to_value(event).unwrap()["data"].clone())
        .collect()
}

pub async fn wait_reconciled(client: &Client) -> Value {
    let deadline = Instant::now() + WAIT;

    loop {
        if let Some(data) = reconciled(client).await.into_iter().next() {
            return data;
        }

        assert!(Instant::now() < deadline, "no run.reconciled event");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub async fn starts_in_journal(client: &Client) -> usize {
    of_type(&journal(client).await, "run.started").len()
}

pub async fn paused_reason(client: &Client, conversation: ConversationId) -> Option<String> {
    crate::support::control::queue_state(client, conversation)
        .await
        .1
}

/* in-process crash mid-turn, then a reconciled restart */
pub async fn crash_and_reconcile(
    server: TestServer,
    adapter: Arc<FakeAdapter>,
    conversation: ConversationId,
    outcome: &str,
) -> TestServer {
    let client = server.client();
    let command = send_new(&client, conversation, &hanging_prompt(outcome, false)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;

    let dir = server.data_dir.clone();

    server.crash();

    let server = TestServer::start(&dir, adapter);

    wait_reconciled(&server.client()).await;

    server
}

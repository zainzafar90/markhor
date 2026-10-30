#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use rusqlite::params;

use support::control::resume;
use support::flow::{command_status, create_conversation, send_new, wait_status};
use support::recovery::{
    RECOVERED_PAUSE, active_run_id, alive, database, hanging_prompt, paused_reason, reconciled,
    wait_reconciled,
};
use support::server::TestServer;

#[tokio::test]
async fn a_reused_pid_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &hanging_prompt("unknown", false)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    server.crash();

    let mut unrelated = std::process::Command::new("sleep")
        .arg("300")
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = unrelated.id();

    database(dir.path())
        .execute(
            "INSERT INTO run_processes VALUES (?1, ?2, 'Thu Jan  1 00:00:00 1970')",
            params![active_run_id(dir.path()), pid],
        )
        .unwrap();

    let server = TestServer::start(dir.path(), adapter);

    wait_reconciled(&server.client()).await;
    assert!(alive(pid), "a marker mismatch must not be killed");
    assert!(unrelated.try_wait().unwrap().is_none());
    unrelated.kill().unwrap();
    unrelated.wait().unwrap();
}

#[tokio::test]
async fn a_reconcile_that_never_answers_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &hanging_prompt("hang", false)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    server.crash();

    let timeout = Duration::from_millis(200);
    let server = TestServer::start_reconcile_timeout(dir.path(), adapter, timeout);
    let client = server.client();
    let data = wait_reconciled(&client).await;

    assert_eq!(data["outcome"], "unknown");
    assert!(
        data["evidence"]
            .as_str()
            .unwrap()
            .contains("no answer within")
    );
    assert_eq!(
        command_status(&client, conversation, command).await,
        CommandStatus::DispatchUnknown
    );
}

#[tokio::test]
async fn a_disabled_harness_stays_dispatch_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let fake = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), fake.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &hanging_prompt("completed", false)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    server.crash();

    let codex = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Codex, codex.clone())]);
    let client = server.client();

    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        command_status(&client, conversation, command).await,
        CommandStatus::DispatchUnknown
    );
    assert!(reconciled(&client).await.is_empty());
    assert_eq!(fake.reconciles().len() + codex.reconciles().len(), 0);
}

#[tokio::test]
async fn recovery_pauses_the_queue_and_resends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let prompt = hanging_prompt("completed:Done before the crash", false);
    let command = send_new(&client, conversation, &prompt).await;
    let behind = send_new(&client, conversation, "queued behind").await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        paused_reason(&client, conversation).await.as_deref(),
        Some(RECOVERED_PAUSE)
    );
    assert_eq!(
        command_status(&client, conversation, behind).await,
        CommandStatus::Queued
    );
    assert_eq!(adapter.starts().len(), 1, "no second start_turn");

    let asked = adapter.reconciles();
    let started = &adapter.starts()[0];

    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].prompt, prompt);
    assert_eq!(asked[0].cwd, started.cwd);
    assert_eq!(asked[0].native_session_id, started.native_session_id);
    assert_eq!(asked[0].resume, started.resume);
    assert!(asked[0].dispatched_at.ends_with('Z'));

    assert_eq!(resume(&client, conversation).await, 200);
    wait_status(&client, conversation, behind, CommandStatus::Completed).await;
    assert_eq!(adapter.starts().len(), 2);
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{ConversationId, ScriptRunId};
use serde_json::json;

use support::script_flow::{ended, script, set_scripts, start};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

struct Descendant(u32);

impl Descendant {
    fn alive(&self) -> bool {
        let pid = libc::pid_t::try_from(self.0).unwrap();

        unsafe { libc::kill(pid, 0) == 0 }
    }
}

impl Drop for Descendant {
    fn drop(&mut self) {
        let pid = libc::pid_t::try_from(self.0).unwrap();

        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
}

async fn descendant(path: &Path) -> Descendant {
    let deadline = Instant::now() + Duration::from_secs(10);

    loop {
        if let Ok(text) = std::fs::read_to_string(path)
            && let Ok(pid) = text.trim().parse()
        {
            return Descendant(pid);
        }

        assert!(Instant::now() < deadline, "script never spawned its child");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn running(
    server: &TestServer,
    exit: bool,
    timeout: u32,
) -> (ConversationId, ScriptRunId, PathBuf) {
    let client = server.client();
    let repo = make_repo(&home(server).join("site"));
    let project = open_project(&client, &repo).await;
    let ending = if exit { "exit 0" } else { "wait" };
    let command = format!(
        "/bin/sh -c 'trap \"\" TERM; echo $$ > child.pid; while :; do sleep 1; done' &
         while [ ! -s child.pid ]; do sleep 0.01; done; {ending}"
    );

    assert_eq!(
        set_scripts(&client, project, json!([script("dev", &command, timeout)]))
            .await
            .status,
        200
    );

    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let id = ScriptRunId::new_v7();

    assert_eq!(start(&client, chat, id, "dev").await.status, 201);

    (chat, id, repo.join("child.pid"))
}

#[tokio::test]
async fn successful_scripts_kill_term_resistant_descendants_before_finishing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _, path) = running(&server, true, 30).await;
    let child = descendant(&path).await;

    ended(&server.client(), chat, "dev").await;

    assert!(!child.alive(), "terminal run left a descendant running");
}

#[tokio::test]
async fn stopping_a_script_kills_its_group_even_when_the_leader_exits_on_term() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, id, path) = running(&server, false, 30).await;
    let child = descendant(&path).await;
    let client = server.client();

    client
        .post(&format!("/v1/script-runs/{id}/stop"), &json!({}))
        .await;
    ended(&client, chat, "dev").await;

    assert!(!child.alive(), "Stop lost the leader's descendants");
}

#[tokio::test]
async fn timeout_kills_term_resistant_descendants_before_reporting_timed_out() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _, path) = running(&server, false, 1).await;
    let child = descendant(&path).await;

    ended(&server.client(), chat, "dev").await;

    assert!(!child.alive(), "timeout left a descendant running");
}

#[tokio::test]
async fn graceful_shutdown_waits_until_script_descendants_are_dead() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _, path) = running(&server, false, 30).await;
    let child = descendant(&path).await;

    server.stop();

    assert!(!child.alive(), "shutdown returned before script cleanup");
}

#[tokio::test]
async fn losing_the_server_still_cleans_up_script_descendants_without_a_reboot() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _, path) = running(&server, false, 30).await;
    let child = descendant(&path).await;

    server.crash();

    let deadline = Instant::now() + Duration::from_secs(6);

    while child.alive() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    assert!(!child.alive(), "parent death left an unrecorded descendant");
}

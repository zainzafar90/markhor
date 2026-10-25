#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use zenro_adapter_fake::{
    APPROVAL_DIRECTIVE, Barriers, FakeAdapter, HANG_DIRECTIVE, QUESTION_DIRECTIVE, Script,
};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{CommandId, ConversationId};

use support::approval::{decide, wait_approval};
use support::binary::{text, zenro_cli};
use support::client::Client;
use support::control::resolve;
use support::flow::{create_conversation, send_new, wait_status};
use support::question::{answer, wait_question};
use support::recovery::{crash_and_reconcile, database};
use support::server::TestServer;
use support::snapshot::snapshot;
use support::usage_flow::usage_flow;
use support::workspace_flow::workspace_flow;

const QUERIES: [&str; 5] = ["Echo", "Recovered", "readme", "allowed", "denied"];

/* proves the rebuild derives, not keeps */
const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
UPDATE command_states SET status = 'queued', run_id = NULL, resolution = NULL, edited_text = NULL;
UPDATE approvals SET status = 'pending', resolved_at = NULL;
UPDATE questions SET status = 'pending', answers = '[]', answered_at = NULL;
UPDATE conversations SET revision = 0, next_ordinal = 1, queue_paused_reason = 'tampered',
    resume_session_id = NULL, last_activity_at = 'x', title = 'tampered', title_source = NULL,
    project_id = NULL, worktree_id = NULL, archived_at = NULL, subagents = 'off',
    default_model = 'tampered', permission_mode = 'auto', plan = 'on', effort = 'x';
DELETE FROM usage_checkpoints;
DELETE FROM usage_limits;
DELETE FROM worktrees;
DELETE FROM project_references;
DELETE FROM projects;
DELETE FROM imported_sessions; DELETE FROM todo_lists;
";

async fn send_and_wait(client: &Client, id: ConversationId, prompt: &str, until: CommandStatus) {
    let command = send_new(client, id, prompt).await;

    wait_status(client, id, command, until).await;
}

async fn approve(client: &Client, prompt: &str, decision: &str) {
    let id = create_conversation(client).await;
    let command = send_new(client, id, &format!("{APPROVAL_DIRECTIVE} {prompt}")).await;
    let approval = wait_approval(client, id).await;

    assert_eq!(decide(client, approval, decision).await.status, 200);
    wait_status(client, id, command, CommandStatus::Completed).await;
}

async fn ask(client: &Client) {
    let id = create_conversation(client).await;
    let command = send_new(client, id, &format!("{QUESTION_DIRECTIVE} pick one")).await;
    let question = wait_question(client, id).await;
    let other = json!({ "action": "answer",
        "answers": [{ "question_id": "q1", "labels": [], "other": "Bun test" }] });

    assert_eq!(answer(client, question, &other).await.status, 200);
    wait_status(client, id, command, CommandStatus::Completed).await;
}

/* interrupted run, then a cancelled message */
async fn interrupt_and_cancel(client: &Client, adapter: &Arc<FakeAdapter>) {
    let id = create_conversation(client).await;
    let running = send_new(client, id, &format!("{HANG_DIRECTIVE} stop me")).await;

    wait_status(client, id, running, CommandStatus::Running).await;

    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": adapter.starts().last().unwrap().run_id,
    });
    let path = format!("/v1/conversations/{id}/commands");

    assert_eq!(client.post(&path, &interrupt).await.status, 201);
    wait_status(client, id, running, CommandStatus::Interrupted).await;

    let parked = send_new(client, id, "never runs").await;

    assert_eq!(resolve(client, parked, "cancel").await.0, 200);
}

fn recovery_notes(snapshot: &Value) -> Vec<Value> {
    snapshot["pages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|pages| pages.as_array().unwrap())
        .flat_map(|page| page["blocks"].as_array().unwrap())
        .filter(|block| block["kind"] == "user_text" && !block["recovery"].is_null())
        .map(|block| block["recovery"].clone())
        .collect()
}

fn assert_titles(snapshot: &Value) {
    let titles: Vec<&str> = snapshot["list"]["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|summary| summary["title"].as_str().unwrap())
        .collect();

    assert!(titles.contains(&"Renamed by hand"), "{titles:?}");
    assert!(
        titles.contains(&format!("{APPROVAL_DIRECTIVE} allow me").as_str()),
        "{titles:?}"
    );
}

async fn rebuild(dir: &Path) -> (bool, String) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];
    let output = zenro_cli(&args).await;

    (output.status.success(), text(&output.stderr))
}

#[tokio::test]
async fn rebuild_recreates_every_page_summary_and_search() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("Reading the readme")
            .tool_call("t1", "Read", "{\"file_path\":\"README.md\"}")
            .tool_result("t1", false, &"zenro readme line\n".repeat(400))
            .usage(10, 2)
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let first = create_conversation(&client).await;

    send_and_wait(&client, first, "show the readme", CommandStatus::Completed).await;
    send_and_wait(&client, first, "plain hello", CommandStatus::Completed).await;

    let renamed = json!({ "title": "Renamed by hand" });

    assert_eq!(
        client
            .post(&format!("/v1/conversations/{first}/title"), &renamed)
            .await
            .status,
        200
    );
    approve(&client, "allow me", "allow").await;
    approve(&client, "deny me", "deny").await;
    ask(&client).await;
    interrupt_and_cancel(&client, &adapter).await;
    workspace_flow(&client, &support::workspace::home(&server)).await;
    usage_flow(&client, &adapter).await;
    support::controls_flow::controls_flow(&client, &adapter).await;
    support::import::import_flow(&client, &adapter, &support::workspace::home(&server)).await;

    let recovered = create_conversation(&client).await;
    let outcome = "completed:Recovered answer";
    let server = crash_and_reconcile(server, adapter.clone(), recovered, outcome).await;

    server.stop();

    let server = TestServer::start(dir.path(), adapter.clone());
    let before = snapshot(&server.client(), dir.path(), &QUERIES).await;
    let (refused, why) = rebuild(dir.path()).await;

    assert!(!refused, "rebuild must refuse while a server runs");
    assert!(why.contains("stop that server"), "{why}");
    server.stop();
    database(dir.path()).execute_batch(TAMPER).unwrap();

    let (rebuilt, why) = rebuild(dir.path()).await;

    assert!(rebuilt, "{why}");

    let server = TestServer::start(dir.path(), adapter);
    let after = snapshot(&server.client(), dir.path(), &QUERIES).await;

    assert_eq!(before["searches"][1]["hits"].as_array().unwrap().len(), 2);
    assert_titles(&before);
    assert_eq!(
        recovery_notes(&before),
        vec![json!({ "outcome": "completed", "evidence": "fake history says completed" })]
    );
    assert_eq!(after, before);
}

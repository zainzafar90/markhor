use std::time::Duration;

use markhor_adapter_claude::{ClaudeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, CutQuery};
use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use tempfile::TempDir;

use crate::fake_claude::fixtures;

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

/* adapter folder empty; history is in the account's */
fn world() -> (ClaudeAdapter, TempDir, TempDir) {
    let default = TempDir::new().unwrap();
    let account = TempDir::new().unwrap();
    let adapter = ClaudeAdapter::new(Some("/nonexistent/claude".into()), Timeouts::default())
        .with_config_root(default.path().to_path_buf());

    (adapter, default, account)
}

fn write_history(account: &TempDir, name: &str) {
    let project = account.path().join("projects/-tmp-work");

    std::fs::create_dir_all(&project).unwrap();
    std::fs::copy(
        fixtures().join("history").join(name),
        project.join(format!("{SESSION}.jsonl")),
    )
    .unwrap();
}

fn ask(config_dir: Option<&TempDir>) -> ReconcileRequest {
    ReconcileRequest {
        started: false,
        steers: Vec::new(),
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(SESSION.to_owned()),
        cwd: "/tmp/work".to_owned(),
        prompt: "Say hello".to_owned(),
        dispatched_at: "2026-10-24T10:00:00.000Z".to_owned(),
        resume: true,
        shown_text: String::new(),
        config_dir: config_dir.map(|dir| dir.path().to_path_buf()),
        transcript_boundary: None,
    }
}

async fn verdict(adapter: &ClaudeAdapter, request: ReconcileRequest) -> Reconciled {
    let receiver = adapter.reconcile(request).unwrap();

    tokio::time::timeout(Duration::from_secs(5), receiver)
        .await
        .expect("reconcile timed out")
        .unwrap()
}

#[tokio::test]
async fn a_turn_recovered_for_an_account_reads_that_accounts_history() {
    let (adapter, _default, account) = world();

    write_history(&account, "completed.jsonl");

    let found = verdict(&adapter, ask(Some(&account))).await;

    assert!(matches!(found, Reconciled::Completed { .. }), "{found:?}");
}

#[tokio::test]
async fn the_same_turn_without_an_account_does_not_find_the_accounts_history() {
    let (adapter, _default, account) = world();

    write_history(&account, "completed.jsonl");

    let found = verdict(&adapter, ask(None)).await;

    assert!(matches!(found, Reconciled::Unknown { .. }), "{found:?}");
}

#[test]
fn a_rewind_cut_is_found_in_the_accounts_history() {
    let (adapter, _default, account) = world();
    let project = account.path().join("projects/-tmp-work");
    let run = RunId::new_v7();
    let line = |kind: &str, uuid: &str, parent: &str| {
        format!(
            "{{\"type\":\"{kind}\",\"uuid\":\"{uuid}\",\"parentUuid\":{parent},\"isSidechain\":false}}"
        )
    };

    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join(format!("{SESSION}.jsonl")),
        [
            line("user", "u1", "null"),
            line("assistant", "a1", "\"u1\""),
            line("user", &run.to_string(), "\"a1\""),
        ]
        .join("\n"),
    )
    .unwrap();

    let query = |config_dir: Option<&TempDir>| CutQuery {
        cwd: "/tmp/work".to_owned(),
        native_session_id: NativeSessionId(SESSION.to_owned()),
        drops_run: run,
        kept_ref: None,
        dropped_ref: None,
        kept_run: None,
        later_runs: Vec::new(),
        later_refs: Vec::new(),
        config_dir: config_dir.map(|dir| dir.path().to_path_buf()),
    };

    assert_eq!(
        adapter.resolve_cut(query(Some(&account))),
        Ok(Some("a1".to_owned()))
    );
    assert!(adapter.resolve_cut(query(None)).is_err());
}

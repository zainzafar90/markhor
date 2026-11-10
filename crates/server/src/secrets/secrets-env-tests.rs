use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use markhor_contract::ids::ScriptRunId;
use tokio::io::AsyncReadExt;

use super::approvals::approve;
use super::env_parse::parse_env;
use super::project_env::project_env_with;
use crate::scripts::output::OutputTail;
use crate::scripts::process::{ScriptJob, spawn_script};

const SECRET: &str = "s3cr3t-value-xyz";
pub(super) const WAIT: Duration = Duration::from_secs(10);

pub(super) fn project(json: &str, op_script: &str) -> (tempfile::TempDir, String, OsString) {
    let (dir, root, op) = bare(json, op_script);

    approve(&dir.path().join("data"), &root, &parse_env(json).unwrap()).expect("approve");

    (dir, root, op)
}

pub(super) fn bare(json: &str, op_script: &str) -> (tempfile::TempDir, String, OsString) {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = std::fs::canonicalize(dir.path()).expect("canonical");
    let op = root.join("op");

    std::fs::create_dir_all(root.join("data")).expect("data");
    std::fs::write(root.join("markhor.json"), json).expect("json");
    std::fs::write(&op, format!("#!/bin/sh\n{op_script}\n")).expect("op");
    std::fs::set_permissions(&op, std::fs::Permissions::from_mode(0o755)).expect("chmod");

    (
        dir,
        root.to_string_lossy().into_owned(),
        op.into_os_string(),
    )
}

pub(super) fn data(dir: &tempfile::TempDir) -> std::path::PathBuf {
    dir.path().join("data")
}

#[test]
fn reserved_and_bad_names_are_refused() {
    for name in [
        "MARKHOR_TOKEN",
        "PATH",
        "LD_PRELOAD",
        "DYLD_X",
        "TERM",
        "1A",
        "A-B",
        "",
    ] {
        let json = format!(r#"{{"env":{{"{name}":"x"}}}}"#);

        assert!(parse_env(&json).is_err(), "{name}");
    }
    assert!(parse_env(r#"{"env":{"API_URL":"https://x"}}"#).is_ok());
    assert!(parse_env(r#"{"env":{"A":1}}"#).is_err());
    assert!(parse_env(r#"{"scripts":[]}"#).unwrap().is_empty());
}

#[tokio::test]
async fn stored_env_reaches_a_spawned_script_and_output_hides_it() {
    let json = r#"{"env":{"PLAIN":"keep","TOKEN":"op://Dev/Github/token"}}"#;
    let (_dir, root, op) = project(json, &format!("printf '%s' {SECRET}"));
    let env = project_env_with(&root, Some(&data(&_dir)), &op, WAIT)
        .await
        .expect("env");
    let job = ScriptJob {
        run_id: ScriptRunId::new_v7(),
        origin: "chat-1".to_owned(),
        command: "echo \"$PLAIN $TOKEN\"".to_owned(),
        cwd: root.clone().into(),
        project_root: root,
        timeout: WAIT,
        env: env.clone(),
    };
    let mut child = spawn_script(&job).expect("spawn");
    let _stdin = child.stdin.take();
    let mut out = String::new();

    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .await
        .unwrap();
    assert_eq!(out.trim(), format!("keep {SECRET}"));

    let mut tail = OutputTail::default();

    tail.hide(env.hidden());
    tail.push(out.as_bytes());
    assert_eq!(tail.text().trim(), "keep ***");
    assert!(!format!("{env:?}").contains(SECRET));
}

#[tokio::test]
async fn a_failed_read_names_the_variable_and_hides_the_value() {
    let json = r#"{"env":{"DB_PASS":"op://Dev/Db/password"}}"#;
    let (_dir, root, op) = project(json, &format!("echo {SECRET}; exit 1"));
    let error = project_env_with(&root, Some(&data(&_dir)), &op, WAIT)
        .await
        .unwrap_err()
        .to_string();

    assert!(error.contains("DB_PASS") && !error.contains(SECRET));
}

#[tokio::test]
async fn a_missing_cli_blocks_with_the_variable_name() {
    let json = r#"{"env":{"TOKEN":"op://Dev/Github/token"}}"#;
    let (_dir, root, _) = project(json, "exit 0");
    let error = project_env_with(&root, Some(&data(&_dir)), "/nonexistent/op".as_ref(), WAIT)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("TOKEN"));
}

#[tokio::test]
async fn no_file_or_no_env_means_no_op_call() {
    let (_dir, root, op) = project(r#"{"scripts":[]}"#, "exit 1");

    assert_eq!(
        project_env_with(&root, Some(&data(&_dir)), &op, WAIT)
            .await
            .unwrap()
            .pairs()
            .count(),
        0
    );
}

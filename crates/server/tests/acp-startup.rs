#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Output;

use support::acp::fake_agent;
use support::binary::{markhor_cli, markhor_exit, text};

#[tokio::test]
async fn a_hand_edited_agents_file_with_a_relative_command_stops_serve_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("acp-agents.json");

    std::fs::write(
        &path,
        r#"{"agents":[{"id":"hermes","label":"H","command":"hermes","args":[],"env_allow":[]}]}"#,
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();

    let (status, stderr) = markhor_exit(dir.path(), &["--harness", "fake"]).await;

    assert!(!status.success());
    assert!(stderr.contains("absolute path"), "{stderr}");
}

#[tokio::test]
async fn the_acp_harness_without_any_configured_agent_is_refused_at_startup() {
    let dir = tempfile::tempdir().unwrap();
    let (status, stderr) = markhor_exit(dir.path(), &["--harness", "acp"]).await;

    assert!(!status.success());
    assert!(stderr.contains("markhor acp add"), "{stderr}");
}

async fn acp(data: &Path, args: &[&str]) -> Output {
    let mut all: Vec<&OsStr> = vec!["acp".as_ref()];

    all.extend(args.iter().map(|arg| OsStr::new(*arg)));
    all.extend(["--data-dir".as_ref(), data.as_os_str()]);

    markhor_cli(&all).await
}

#[tokio::test]
async fn add_list_and_remove_manage_the_agents_file_and_a_preset_waits_for_yes() {
    let dir = tempfile::tempdir().unwrap();
    let script = fake_agent();
    let script = script.to_str().unwrap();
    let preset = acp(dir.path(), &["add", "gemini"]).await;

    assert!(!preset.status.success());
    assert!(String::from_utf8_lossy(&preset.stderr).contains("--yes"));

    let add = acp(
        dir.path(),
        &["add", "mine", "--command", script, "--arg", "--stdio"],
    )
    .await;

    assert!(
        add.status.success(),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );

    let list = acp(dir.path(), &["list"]).await;

    assert!(
        text(&list.stdout).starts_with("mine\tmine\t"),
        "{}",
        text(&list.stdout)
    );
    assert!(acp(dir.path(), &["remove", "mine"]).await.status.success());
    assert!(!acp(dir.path(), &["remove", "mine"]).await.status.success());
}

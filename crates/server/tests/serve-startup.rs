#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use zenro_contract::reply::EnvironmentInfo;

use support::binary::{spawn_zenro, zenro_exit};
use support::flow::create_conversation;

#[tokio::test]
async fn a_second_server_on_the_same_folder_exits_with_a_clear_error() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().file_name().unwrap().to_str().unwrap().to_owned();
    let mut first = spawn_zenro(dir.path()).await;
    let (status, stderr) = zenro_exit(dir.path(), &["--harness", "fake"]).await;

    assert!(!status.success(), "{status:?}");
    assert!(stderr.contains("already owns the data folder"), "{stderr}");
    assert!(stderr.contains(&folder), "names the folder: {stderr}");
    create_conversation(&first.client).await;

    first.child.kill().await.unwrap();

    let second = spawn_zenro(dir.path()).await;
    let info = second.client.get("/v1/environment").await;

    assert_eq!(info.status, 200, "kill -9 left no stale lock");
}

#[tokio::test]
async fn harnesses_without_an_adapter_are_refused_at_startup() {
    let dir = tempfile::tempdir().unwrap();

    for (harness, wording) in [("codex", "not built"), ("opencode", "not built")] {
        let (status, stderr) = zenro_exit(dir.path(), &["--harness", harness]).await;

        assert!(!status.success(), "{harness}: {status:?}");
        assert!(
            stderr.contains(harness) && stderr.contains(wording),
            "{stderr}"
        );
    }

    let (status, stderr) = zenro_exit(dir.path(), &["--harness", "pi"]).await;

    assert!(!status.success());
    assert!(stderr.contains("pi is not one of"), "{stderr}");

    let twice = ["--harness", "fake", "--harness", "fake"];
    let (status, stderr) = zenro_exit(dir.path(), &twice).await;

    assert!(!status.success());
    assert!(stderr.contains("enabled twice"), "{stderr}");
}

#[tokio::test]
async fn the_first_harness_flag_is_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let args = ["--harness", "fake", "--harness", "claude"];
    let server = support::binary::spawn_zenro_with(dir.path(), &args, &[]).await;
    let info: EnvironmentInfo = server.client.get("/v1/environment").await.json();
    let listed: Vec<&str> = info.harnesses.iter().map(|h| h.as_str()).collect();

    assert_eq!(listed, vec!["fake", "claude"]);

    let bare = tempfile::tempdir().unwrap();
    let server = support::binary::spawn_zenro_with(bare.path(), &[], &[]).await;
    let info: EnvironmentInfo = server.client.get("/v1/environment").await.json();

    assert_eq!(info.harnesses.len(), 1);
    assert_eq!(info.harnesses[0].as_str(), "claude", "no flag means claude");
}

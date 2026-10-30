#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::reply::EnvironmentInfo;

use support::binary::{markhor_exit, spawn_markhor};
use support::flow::create_conversation;

#[tokio::test]
async fn a_second_server_on_the_same_folder_exits_with_a_clear_error() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().file_name().unwrap().to_str().unwrap().to_owned();
    let mut first = spawn_markhor(dir.path()).await;
    let (status, stderr) = markhor_exit(dir.path(), &["--harness", "fake"]).await;

    assert!(!status.success(), "{status:?}");
    assert!(stderr.contains("already owns the data folder"), "{stderr}");
    assert!(stderr.contains(&folder), "names the folder: {stderr}");
    create_conversation(&first.client).await;

    first.child.kill().await.unwrap();

    let second = spawn_markhor(dir.path()).await;
    let info = second.client.get("/v1/environment").await;

    assert_eq!(info.status, 200, "kill -9 left no stale lock");
}

#[tokio::test]
async fn unknown_and_duplicate_harnesses_are_refused_at_startup() {
    let dir = tempfile::tempdir().unwrap();

    let (status, stderr) = markhor_exit(dir.path(), &["--harness", "gpt"]).await;

    assert!(!status.success());
    assert!(stderr.contains("gpt is not one of"), "{stderr}");

    let twice = ["--harness", "fake", "--harness", "fake"];
    let (status, stderr) = markhor_exit(dir.path(), &twice).await;

    assert!(!status.success());
    assert!(stderr.contains("enabled twice"), "{stderr}");
}

#[tokio::test]
async fn the_first_harness_flag_is_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let args = ["--harness", "fake", "--harness", "claude"];
    let server = support::binary::spawn_markhor_with(dir.path(), &args, &[]).await;
    let info: EnvironmentInfo = server.client.get("/v1/environment").await.json();
    let listed: Vec<&str> = info.harnesses.iter().map(|h| h.as_str()).collect();

    assert_eq!(listed, vec!["fake", "claude"]);

    let bare = tempfile::tempdir().unwrap();
    let server = support::binary::spawn_markhor_with(bare.path(), &[], &[]).await;
    let info: EnvironmentInfo = server.client.get("/v1/environment").await.json();

    assert_eq!(info.harnesses.len(), 1);
    assert_eq!(info.harnesses[0].as_str(), "claude", "no flag means claude");
}

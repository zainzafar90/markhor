#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};

use support::server::TestServer;
use support::workspace::{home, make_repo, only, open_project, worktree_chat, worktrees};

#[tokio::test]
async fn orphan_folders_wait_an_hour_and_sizes_fill_in_after_the_first_list() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, _) = worktree_chat(&client, project).await;
    let stray = repo.join(".markhor-worktrees/stray");

    std::fs::create_dir_all(&stray).unwrap();

    assert!(
        worktrees(&client, project).await["untracked"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    std::process::Command::new("touch")
        .args(["-t", "202001010000", stray.to_str().unwrap()])
        .status()
        .unwrap();

    assert_eq!(
        worktrees(&client, project).await["untracked"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    tokio::time::sleep(Duration::from_millis(500)).await;

    let list = worktrees(&client, project).await;

    assert!(only(&list)["size_bytes"].as_u64().unwrap() > 0, "{list}");
}

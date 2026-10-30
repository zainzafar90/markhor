#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;
use support::terminal::Shell;
use support::workspace::{error_code, git, home, make_repo, new_chat, open_project, worktree_chat};

#[tokio::test]
async fn a_shell_from_another_project_cd_into_the_worktree_blocks_destructive_actions() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = support::terminal_world::terminal_client(&server);
    let repo = make_repo(&home(&server).join("site"));
    let other = make_repo(&home(&server).join("other"));
    let project = open_project(&client, &repo).await;
    let other = open_project(&client, &other).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let (other_chat, _) = new_chat(&client, other, "in_folder").await;
    let id = created["worktree_id"].as_str().unwrap();
    let folder = created["cwd"].as_str().unwrap();
    let branch = git(
        std::path::Path::new(folder),
        &["symbolic-ref", "--short", "HEAD"],
    );
    let marker = std::path::Path::new(folder).join("arrived");
    let mut shell = Shell::start(&client, other_chat).await;

    shell
        .type_text(&client, &format!("cd '{folder}' && touch arrived\n"))
        .await;
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while !marker.exists() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    std::fs::remove_file(marker).unwrap();

    for (path, body) in [
        (
            format!("/v1/worktrees/{id}/rename-branch"),
            json!({"branch": "unsafe"}),
        ),
        (format!("/v1/conversations/{chat}/move-to-local"), json!({})),
        (
            format!("/v1/worktrees/{id}/force-remove"),
            json!({"confirmation": branch, "uncommitted": 0, "unpushed": 0}),
        ),
    ] {
        let result = client.post(&path, &body).await;

        assert!(
            result.status >= 400 || result.value()["removal"]["outcome"]["type"] == "kept",
            "{}",
            result.body
        );
        assert!(std::path::Path::new(folder).exists());
    }

    let renamed = client
        .post(
            &format!("/v1/worktrees/{id}/rename-branch"),
            &json!({"branch": "unsafe"}),
        )
        .await;

    assert_eq!(error_code(&renamed), "run_active", "{}", renamed.body);
    shell.close(&client).await;
}

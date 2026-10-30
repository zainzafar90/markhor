#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::folder_files::FileText;
use serde_json::json;

use support::git_actions::{repo_with_remote, write_hook};
use support::server::TestServer;
use support::workspace::{error_code, open_project, worktree_chat};

async fn wait_for(path: &Path) {
    for _ in 0..200 {
        if path.exists() {
            return;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    panic!("{} never appeared", path.display());
}

#[tokio::test]
async fn a_save_queued_behind_a_git_action_obeys_a_switch_turned_off_meanwhile() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();
    let (started, release) = (
        dir.path().join("hook-started"),
        dir.path().join("hook-release"),
    );
    let script = format!(
        "touch '{}'; while [ ! -f '{}' ]; do sleep 0.05; done",
        started.display(),
        release.display()
    );

    write_hook(&repo, "pre-push", &script);
    std::fs::write(folder.join("a.txt"), "a\n").unwrap();

    let publishing = tokio::spawn({
        let client = client.clone();

        async move {
            client
                .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
                .await
        }
    });

    wait_for(&started).await;

    let opened: FileText = client
        .get(&format!("/v1/conversations/{chat}/file?path=README.md"))
        .await
        .json();
    let before = std::fs::read(folder.join("README.md")).unwrap();
    let saving = tokio::spawn({
        let client = client.clone();
        let body = json!({
            "path": "README.md",
            "text": "changed\n",
            "expected_hash": opened.exact.unwrap().hash,
            "overwrite_confirmed": false,
        });

        async move {
            client
                .post(&format!("/v1/conversations/{chat}/file"), &body)
                .await
        }
    });

    tokio::time::sleep(Duration::from_millis(500)).await;

    let off = client
        .post("/v1/settings/file-edits", &json!({ "enabled": false }))
        .await;

    assert_eq!(off.status, 200, "{}", off.body);
    std::fs::write(&release, "").unwrap();
    publishing.await.unwrap();

    let refused = saving.await.unwrap();

    assert_eq!(
        (refused.status, error_code(&refused).as_str()),
        (422, "unsupported"),
        "{}",
        refused.body
    );
    assert_eq!(std::fs::read(folder.join("README.md")).unwrap(), before);
}

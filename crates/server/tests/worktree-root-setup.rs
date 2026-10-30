#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;
use support::workspace::{
    error_code, home, make_repo, only, open_project, worktree_chat, worktrees,
};

#[tokio::test]
async fn a_custom_root_holds_new_worktrees_and_old_ones_stay_managed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, inside) = worktree_chat(&client, project).await;
    let root = home(&server).join("trees");
    let set = client
        .post(
            "/v1/settings/worktrees",
            &json!({ "worktrees_root": root.to_str().unwrap() }),
        )
        .await;

    assert_eq!(set.status, 200, "{}", set.body);

    let (_, outside) = worktree_chat(&client, project).await;
    let folder = Path::new(outside["cwd"].as_str().unwrap());

    assert!(
        folder.starts_with(root.join(project.to_string())),
        "{folder:?}"
    );

    let reset = client
        .post("/v1/settings/worktrees", &json!({ "worktrees_root": "" }))
        .await
        .value();

    assert_eq!(reset["previous_roots"].as_array().unwrap().len(), 1);
    assert_eq!(reset["worktrees_root"], json!(null));

    let list = worktrees(&client, project).await;

    assert_eq!(list["worktrees"].as_array().unwrap().len(), 2);

    let first = list["worktrees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["path"] == inside["cwd"])
        .unwrap();
    let removed = client
        .post(
            &format!(
                "/v1/worktrees/{}/remove",
                first["worktree_id"].as_str().unwrap()
            ),
            &json!({}),
        )
        .await;

    assert_eq!(removed.value()["outcome"], "removed");
    assert!(!Path::new(inside["cwd"].as_str().unwrap()).exists());
}

#[tokio::test]
async fn bad_roots_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let git_dir = home(&server).join("repo/.git/trees");

    for root in ["/", "relative/dir", git_dir.to_str().unwrap()] {
        let reply = client
            .post("/v1/settings/worktrees", &json!({ "worktrees_root": root }))
            .await;

        assert_eq!(error_code(&reply), "invalid", "{root}");
    }
}

#[tokio::test]
async fn env_files_are_copied_and_setup_stages_are_listed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::fs::write(repo.join(".env"), "A=1\n").unwrap();
    std::fs::write(dir.path().join("secret"), "s").unwrap();
    std::os::unix::fs::symlink(dir.path().join("secret"), repo.join(".env.link")).unwrap();

    let project = open_project(&client, &repo).await;
    let saved = client
        .post(
            &format!("/v1/projects/{project}/worktree-env-copy"),
            &json!({ "paths": [".env*"] }),
        )
        .await;

    assert_eq!(saved.status, 200, "{}", saved.body);

    let bad = client
        .post(
            &format!("/v1/projects/{project}/worktree-env-copy"),
            &json!({ "paths": ["../x"] }),
        )
        .await;

    assert_eq!(error_code(&bad), "invalid");

    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    assert_eq!(
        std::fs::read_to_string(folder.join(".env")).unwrap(),
        "A=1\n"
    );
    assert!(
        !folder.join(".env.link").exists(),
        "links are never followed"
    );

    let setup = client
        .get(&format!("/v1/conversations/{chat}/worktree-setup"))
        .await
        .value();

    assert_eq!(setup["steps"][0]["stage"], "copy_files");
    assert_eq!(setup["steps"][0]["status"], "failed");
    assert_eq!(setup["steps"][1]["status"], "skipped");

    let cancel = client
        .post(
            &format!("/v1/conversations/{chat}/worktree-setup/cancel"),
            &json!({}),
        )
        .await;
    let rerun = client
        .post(
            &format!("/v1/conversations/{chat}/worktree-setup/rerun"),
            &json!({}),
        )
        .await;

    assert_eq!(error_code(&cancel), "not_found");
    assert_eq!(rerun.status, 200, "{}", rerun.body);
    assert_eq!(rerun.value()["steps"][0]["stage"], "copy_files");
    assert_eq!(
        only(&support::workspace::wait_worktree_counts(&client, project, 1, 0).await)["uncommitted"],
        1
    );
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::devices::{as_device, guest_device, start};
use support::workspace::{error_code, home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn guests_read_settings_but_cannot_change_worktree_ownership() {
    let (_dir, server) = start();
    let owner = server.client();
    let guest = guest_device(&server, &owner, "").await;
    let guest = as_device(&server, &guest.token);
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&owner, &repo).await;
    let (chat, created) = worktree_chat(&owner, project).await;
    let id = created["worktree_id"].as_str().unwrap();

    for path in [
        "/v1/settings/worktrees".to_owned(),
        format!("/v1/projects/{project}/worktree-env-copy"),
    ] {
        let view = guest.get(&path).await;
        let expected = owner.get(&path).await;

        assert_eq!(view.status, 200, "{path}: {}", view.body);
        assert_eq!(view.value(), expected.value(), "{path}");
        assert_eq!(
            error_code(&guest.post(&path, &json!({})).await),
            "owner_only",
            "{path}"
        );
    }

    for path in [
        format!("/v1/worktrees/{id}/remove"),
        format!("/v1/worktrees/{id}/force-remove"),
        "/v1/worktrees/cleanup".to_owned(),
        format!("/v1/conversations/{chat}/move-to-local"),
        format!("/v1/conversations/{chat}/move-to-worktree"),
        format!("/v1/worktrees/{id}/rename-branch"),
    ] {
        let reply = guest.post(&path, &json!({})).await;

        assert_eq!(error_code(&reply), "owner_only", "{path}: {}", reply.body);
    }

    assert!(std::path::Path::new(created["cwd"].as_str().unwrap()).exists());
}

#[tokio::test]
async fn force_removal_requires_the_exact_typed_branch_name() {
    let (_dir, server) = start();
    let owner = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&owner, &repo).await;
    let (_, created) = worktree_chat(&owner, project).await;
    let id = created["worktree_id"].as_str().unwrap();
    let folder = std::path::Path::new(created["cwd"].as_str().unwrap());
    let branch = support::workspace::git(folder, &["branch", "--show-current"]);
    let route = format!("/v1/worktrees/{id}/force-remove");
    let counts = json!({ "uncommitted": 0, "unpushed": 0 });
    let missing = owner.post(&route, &counts).await;

    assert_eq!(error_code(&missing), "confirm_required");
    assert!(folder.exists());

    let wrong = owner
        .post(
            &route,
            &json!({
                "uncommitted": 0, "unpushed": 0, "confirmation": "wrong"
            }),
        )
        .await;

    assert_eq!(error_code(&wrong), "confirm_required");
    assert!(folder.exists());

    let confirmed = owner
        .post(
            &route,
            &json!({
                "uncommitted": 0, "unpushed": 0, "confirmation": branch
            }),
        )
        .await;

    assert_eq!(confirmed.status, 200, "{}", confirmed.body);
    assert!(!folder.exists());
}

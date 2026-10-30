#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::git_status::FetchState;
use serde_json::json;

use support::git_actions::{git_post, git_status, refusing_remote};
use support::git_world::{committed_chat, folder_of, world};
use support::workspace::{error_code, git, home, make_repo, new_chat, open_project, worktree_chat};

#[tokio::test]
async fn status_reads_changes_then_upstream_counts_after_a_push() {
    let world = world().await;
    let client = &world.client;
    let (chat, created) = worktree_chat(client, world.project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();
    std::fs::write(folder.join("b.txt"), "b\n").unwrap();

    let dirty = git_status(client, chat).await;

    assert!(
        dirty
            .branch
            .as_deref()
            .is_some_and(|b| b.starts_with("markhor/"))
    );
    assert_eq!((dirty.base_branch.as_str(), dirty.uncommitted), ("main", 2));
    assert_eq!(dirty.files.len(), 2);
    assert_eq!(
        (dirty.remote.as_deref(), dirty.default_branch.as_deref()),
        (Some("origin"), Some("main"))
    );
    assert_eq!(
        (dirty.upstream, dirty.ahead, dirty.fetch),
        (None, None, FetchState::NotRun)
    );

    git_post(client, chat, "commit", &json!({})).await;

    assert_eq!(git_status(client, chat).await.unpushed, Some(1));

    git_post(client, chat, "push", &json!({})).await;

    let pushed = git_status(client, chat).await;

    assert_eq!((pushed.uncommitted, pushed.unpushed), (0, Some(0)));
    assert_eq!((pushed.ahead, pushed.behind), (Some(0), Some(0)));
    assert!(pushed.upstream.is_some());
}

#[tokio::test]
async fn a_detached_head_is_named_in_status_and_refused_by_commit() {
    let world = world().await;
    let client = &world.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-q", "--detach"]);
    std::fs::write(world.repo.join("a.txt"), "a\n").unwrap();

    let status = git_status(client, chat).await;

    assert!(status.detached && status.branch.is_none());

    let reply = git_post(client, chat, "commit", &json!({ "confirmed": true })).await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (409, "detached_head".to_owned())
    );
}

#[tokio::test]
async fn a_folder_without_a_remote_has_no_push_target() {
    let world = world().await;
    let client = &world.client;
    let bare = make_repo(&home(&world.server).join("solo"));
    let project = open_project(client, &bare).await;
    let (chat, created) = worktree_chat(client, project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();
    git_post(client, chat, "commit", &json!({})).await;

    assert_eq!(git_status(client, chat).await.remote, None);

    let reply = git_post(client, chat, "push", &json!({})).await;

    assert_eq!(error_code(&reply), "invalid", "{}", reply.body);
}

#[tokio::test]
async fn refresh_reports_a_refused_fetch_without_failing_the_read() {
    let world = world().await;
    let client = &world.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(
        &world.repo,
        &["remote", "set-url", "origin", &refusing_remote()],
    );

    let reply = client
        .post(&format!("/v1/conversations/{chat}/git/refresh"), &json!({}))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["fetch"], json!("auth_failed"));
    assert!(!reply.body.contains("ghp_SECRET"));
}

#[tokio::test]
async fn pushing_while_behind_the_remote_says_behind_upstream() {
    let world = world().await;
    let client = world.server.client();
    let (chat, _) = committed_chat(&world).await;
    let sent = git_post(&client, chat, "push", &json!({})).await;
    let branch = sent.value()["branch"].as_str().unwrap().to_owned();
    let other = home(&world.server).join("other");

    git(
        &home(&world.server),
        &[
            "clone",
            "-q",
            world.bare.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    git(&other, &["checkout", "-q", &branch]);
    std::fs::write(other.join("b.txt"), "b\n").unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-q", "-m", "elsewhere"]);
    git(&other, &["push", "-q", "origin", &branch]);

    let refreshed = client
        .post(&format!("/v1/conversations/{chat}/git/refresh"), &json!({}))
        .await;

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(git_status(&client, chat).await.behind, Some(1));

    let refused = git_post(&client, chat, "push", &json!({})).await;

    assert_eq!(
        (refused.status, error_code(&refused)),
        (409, "behind_upstream".to_owned())
    );
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::{git_post, git_status};
use support::git_world::{committed_chat, folder_of, world};
use support::workspace::{error_code, git, home, worktree_chat};

#[tokio::test]
async fn remote_push_default_selects_the_target_in_a_multi_remote_repository() {
    let world = world().await;
    let client = &world.client;

    git(
        &world.repo,
        &["remote", "add", "backup", world.bare.to_str().unwrap()],
    );
    git(&world.repo, &["config", "remote.pushDefault", "backup"]);

    let (chat, created) = worktree_chat(client, world.project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("a.txt"), "a").unwrap();

    let committed = git_post(client, chat, "commit", &json!({})).await;

    assert_eq!(committed.status, 200, "{}", committed.body);
    assert_eq!(
        git_status(client, chat).await.remote.as_deref(),
        Some("backup")
    );

    let pushed = git_post(client, chat, "push", &json!({})).await;

    assert_eq!(pushed.status, 200, "{}", pushed.body);
    assert!(
        git_status(client, chat)
            .await
            .upstream
            .unwrap()
            .starts_with("backup/")
    );
}

#[tokio::test]
async fn an_ambiguous_remote_is_an_error_instead_of_a_publish_to_github_offer() {
    let world = world().await;
    let client = &world.client;

    git(
        &world.repo,
        &["remote", "add", "backup", world.bare.to_str().unwrap()],
    );

    let (chat, _) = worktree_chat(client, world.project).await;

    for reply in [
        client
            .get(&format!("/v1/conversations/{chat}/git/status"))
            .await,
        git_post(client, chat, "refresh", &json!({})).await,
    ] {
        assert_eq!(error_code(&reply), "invalid", "{}", reply.body);
    }
}

#[tokio::test]
async fn a_branch_upstream_is_respected_when_other_remotes_exist() {
    let world = world().await;
    let client = &world.client;
    let (chat, created) = worktree_chat(client, world.project).await;
    let folder = folder_of(&created);
    let branch = git(&folder, &["branch", "--show-current"]);

    git(&folder, &["push", "-q", "-u", "origin", &branch]);
    git(
        &world.repo,
        &["remote", "add", "backup", world.bare.to_str().unwrap()],
    );

    assert_eq!(
        git_status(client, chat).await.remote.as_deref(),
        Some("origin")
    );
}

#[tokio::test]
async fn refresh_fetches_the_upstream_even_when_pushes_default_to_a_fork() {
    let world = world().await;
    let client = &world.client;
    let (chat, folder) = committed_chat(&world).await;
    let pushed = git_post(client, chat, "push", &json!({})).await;

    assert_eq!(pushed.status, 200, "{}", pushed.body);

    let branch = git(&folder, &["branch", "--show-current"]);
    let root = home(&world.server);
    let fork = root.join("fork.git");
    let other = root.join("other");

    std::fs::create_dir(&fork).unwrap();
    git(&fork, &["init", "-q", "--bare"]);
    git(
        &world.repo,
        &["remote", "add", "fork", fork.to_str().unwrap()],
    );
    git(&world.repo, &["config", "remote.pushDefault", "fork"]);
    git(
        &root,
        &[
            "clone",
            "-q",
            world.bare.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    git(&other, &["checkout", &branch]);
    std::fs::write(other.join("b.txt"), "b").unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "remote progress"]);
    git(&other, &["push", "-q", "origin", &branch]);

    let refreshed = git_post(client, chat, "refresh", &json!({})).await;

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(refreshed.value()["remote"], "fork");
    assert_eq!(refreshed.value()["behind"], 1);
}

#[tokio::test]
async fn a_local_tracking_branch_never_turns_refresh_into_a_fetch_of_dot() {
    let world = world().await;
    let client = &world.client;
    let (chat, folder) = committed_chat(&world).await;
    let pushed = git_post(client, chat, "push", &json!({})).await;

    assert_eq!(pushed.status, 200, "{}", pushed.body);

    let branch = git(&folder, &["branch", "--show-current"]);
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
    git(&other, &["checkout", &branch]);
    std::fs::write(other.join("b.txt"), "b").unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "remote progress"]);
    git(&other, &["push", "-q", "origin", &branch]);
    git(
        &folder,
        &["config", &format!("branch.{branch}.remote"), "."],
    );

    let refreshed = git_post(client, chat, "refresh", &json!({})).await;
    let tracking = git(&folder, &["rev-parse", &format!("origin/{branch}")]);

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(tracking, git(&other, &["rev-parse", "HEAD"]));
}

#[tokio::test]
async fn an_empty_push_default_counts_as_unset_instead_of_failing_every_git_read() {
    let world = world().await;
    let client = &world.client;
    let (chat, _) = committed_chat(&world).await;

    git(&world.repo, &["config", "remote.pushDefault", ""]);

    let refreshed = git_post(client, chat, "refresh", &json!({})).await;

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(refreshed.value()["remote"], "origin");
}

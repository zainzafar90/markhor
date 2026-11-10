#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::git_post;
use support::git_world::{World, world};
use support::workspace::{error_code, git, new_chat};

/* a second clone lands one commit on the remote */
fn remote_commit(world: &World, file: &str) {
    let root = world.repo.parent().unwrap();
    let other = root.join("other");

    if !other.exists() {
        git(
            root,
            &[
                "clone",
                "-q",
                world.bare.to_str().unwrap(),
                other.to_str().unwrap(),
            ],
        );
    }

    git(&other, &["pull", "-q"]);
    std::fs::write(other.join(file), "x\n").unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "remote work"]);
    git(&other, &["push", "-q", "origin", "main"]);
}

#[tokio::test]
async fn fetch_updates_the_remote_ref_and_leaves_the_branch_alone() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;
    let before = git(&world.repo, &["rev-parse", "HEAD"]);

    remote_commit(&world, "a.txt");

    let reply = git_post(&world.client, chat, "fetch", &json!({})).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["action"], "fetch");
    assert_eq!(git(&world.repo, &["rev-parse", "HEAD"]), before);
    assert_ne!(git(&world.repo, &["rev-parse", "origin/main"]), before);
}

#[tokio::test]
async fn pull_fast_forwards_and_says_so_when_there_is_nothing_to_pull() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    let idle = git_post(&world.client, chat, "pull", &json!({})).await;

    assert_eq!(idle.value()["done"], json!(false), "{}", idle.body);

    remote_commit(&world, "a.txt");

    let reply = git_post(&world.client, chat, "pull", &json!({})).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["done"], json!(true));
    assert!(world.repo.join("a.txt").exists());
    assert_eq!(git(&world.repo, &["status", "--porcelain"]), "");
}

#[tokio::test]
async fn pull_refuses_a_diverged_branch_and_never_merges() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    std::fs::write(world.repo.join("mine.txt"), "m\n").unwrap();
    git(&world.repo, &["add", "-A"]);
    git(&world.repo, &["commit", "-qm", "mine"]);
    remote_commit(&world, "theirs.txt");

    let head = git(&world.repo, &["rev-parse", "HEAD"]);
    let reply = git_post(&world.client, chat, "pull", &json!({})).await;

    assert_eq!(error_code(&reply), "git_failed", "{}", reply.body);
    assert_eq!(git(&world.repo, &["rev-parse", "HEAD"]), head);
}

#[tokio::test]
async fn pull_refuses_when_local_edits_would_be_overwritten_and_keeps_them() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    remote_commit(&world, "README.md");
    std::fs::write(world.repo.join("README.md"), "mine\n").unwrap();

    let reply = git_post(&world.client, chat, "pull", &json!({})).await;

    assert_eq!(error_code(&reply), "git_failed", "{}", reply.body);
    assert!(
        reply.body.contains("would be overwritten"),
        "{}",
        reply.body
    );
    assert_eq!(
        std::fs::read_to_string(world.repo.join("README.md")).unwrap(),
        "mine\n"
    );
}

#[tokio::test]
async fn pull_with_unrelated_dirty_files_still_fast_forwards() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    remote_commit(&world, "new.txt");
    std::fs::write(world.repo.join("scratch.txt"), "s\n").unwrap();

    let reply = git_post(&world.client, chat, "pull", &json!({})).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(world.repo.join("new.txt").exists());
    assert!(world.repo.join("scratch.txt").exists());
}

#[tokio::test]
async fn pull_refuses_a_branch_with_no_upstream() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-q", "-b", "lonely"]);

    let reply = git_post(&world.client, chat, "pull", &json!({})).await;

    assert_eq!(error_code(&reply), "invalid", "{}", reply.body);
    assert!(reply.body.contains("no upstream"), "{}", reply.body);
}

#[tokio::test]
async fn sync_bodies_reject_unknown_fields() {
    let world = world().await;
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    for action in ["fetch", "pull"] {
        let reply = git_post(&world.client, chat, action, &json!({ "rebase": true })).await;

        assert_eq!(error_code(&reply), "invalid", "{action}: {}", reply.body);
    }
}

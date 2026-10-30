#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::git_post;
use support::git_world::{committed_chat, folder_of, world};
use support::workspace::{error_code, git, new_chat, worktree_chat};

#[tokio::test]
async fn commit_alone_uses_the_template_and_then_says_nothing_to_do() {
    let world = world().await;
    let client = world.server.client();
    let (chat, created) = worktree_chat(&client, world.project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();
    std::fs::write(folder.join("b.txt"), "b\n").unwrap();

    let first = git_post(&client, chat, "commit", &json!({})).await;

    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(first.value()["done"], json!(true));
    assert_eq!(
        first.value()["commit"],
        json!(git(&folder, &["rev-parse", "HEAD"]))
    );
    assert_eq!(
        git(&folder, &["log", "-1", "--format=%B"]),
        "New chat\n\n- a.txt\n- b.txt"
    );

    let again = git_post(&client, chat, "commit", &json!({})).await;

    assert_eq!(
        (again.status, again.value()["done"].clone()),
        (200, json!(false))
    );
}

#[tokio::test]
async fn commit_leaves_out_the_files_the_user_unticked() {
    let world = world().await;
    let client = world.server.client();
    let (chat, created) = worktree_chat(&client, world.project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();
    std::fs::write(folder.join("b.txt"), "b\n").unwrap();

    let stray = git_post(&client, chat, "commit", &json!({ "files": ["../x"] })).await;

    assert_eq!(error_code(&stray), "invalid");
    assert_eq!(
        error_code(&git_post(&client, chat, "commit", &json!({ "files": [] })).await),
        "invalid"
    );

    let reply = git_post(&client, chat, "commit", &json!({ "files": ["a.txt"] })).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        git(&folder, &["show", "--name-only", "--format=", "HEAD"]),
        "a.txt"
    );
    assert_eq!(git(&folder, &["status", "--porcelain"]), "?? b.txt");
}

#[tokio::test]
async fn push_alone_sends_once_and_then_says_nothing_to_do() {
    let world = world().await;
    let client = world.server.client();
    let (chat, folder) = committed_chat(&world).await;
    let first = git_post(&client, chat, "push", &json!({})).await;

    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(first.value()["done"], json!(true));

    let branch = first.value()["branch"].as_str().unwrap().to_owned();

    assert_eq!(
        git(&world.bare, &["rev-parse", &branch]),
        git(&folder, &["rev-parse", "HEAD"])
    );
    assert_eq!(
        git_post(&client, chat, "push", &json!({})).await.value()["done"],
        json!(false)
    );
}

#[tokio::test]
async fn committing_on_the_default_branch_asks_and_can_branch_off() {
    let world = world().await;
    let client = world.server.client();
    let (chat, _) = new_chat(&client, world.project, "in_folder").await;

    std::fs::write(world.repo.join("notes.md"), "notes\n").unwrap();

    let asked = git_post(&client, chat, "commit", &json!({})).await;

    assert_eq!(
        (asked.status, error_code(&asked)),
        (409, "confirm_required".to_owned())
    );
    assert_eq!(git(&world.repo, &["log", "-1", "--format=%s"]), "first");

    let off = git_post(&client, chat, "commit", &json!({ "branch_off": true })).await;
    let branch = off.value()["branch"].as_str().unwrap().to_owned();

    assert_eq!(off.status, 200, "{}", off.body);
    assert!(branch.starts_with("markhor/"), "{branch}");
    assert_eq!(git(&world.repo, &["branch", "--show-current"]), branch);
    assert_eq!(
        git(&world.repo, &["log", "main", "-1", "--format=%s"]),
        "first"
    );
}

#[tokio::test]
async fn a_confirmed_commit_lands_on_the_default_branch() {
    let world = world().await;
    let client = world.server.client();
    let (chat, _) = new_chat(&client, world.project, "in_folder").await;

    std::fs::write(world.repo.join("notes.md"), "notes\n").unwrap();

    let reply = git_post(&client, chat, "commit", &json!({ "confirmed": true })).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        git(&world.repo, &["log", "main", "-1", "--format=%B"]),
        "New chat\n\n- notes.md"
    );
}

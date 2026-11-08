#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::pull_requests::{PrWorld, view_json};
use support::workspace::git;

/* new commit pushed as pr head ref */
fn push_head(world: &PrWorld, parent: &str, note: &str, also_branch: bool) -> String {
    let repo = &world.world.repo;
    let bare = world.world.bare.to_str().unwrap();

    git(repo, &["checkout", "-q", "-B", "scratch", parent]);
    std::fs::write(repo.join("pr-note.txt"), format!("{note}\n")).unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", note]);

    let head = git(repo, &["rev-parse", "HEAD"]);

    git(
        repo,
        &[
            "push",
            "-q",
            "-f",
            bare,
            &format!("{head}:refs/pull/12/head"),
        ],
    );

    if also_branch {
        git(
            repo,
            &[
                "push",
                "-q",
                "-f",
                bare,
                &format!("{head}:refs/heads/feature"),
            ],
        );
    }

    git(repo, &["checkout", "-q", "main"]);
    world.write("view-12.json", &view_json(12, &head));

    head
}

async fn open(world: &PrWorld, chat: ConversationId, head: &str) -> Value {
    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": chat, "head": head });
    let reply = world.world.binary.client.post(&path, &body).await;

    assert!(reply.status == 200 || reply.status == 201, "{}", reply.body);

    reply.value()
}

async fn archive(world: &PrWorld, chat: ConversationId) {
    let path = format!("/v1/conversations/{chat}/archive");

    world.world.binary.client.post(&path, &json!({})).await;
}

fn folder_of(created: &Value) -> PathBuf {
    PathBuf::from(created["cwd"].as_str().unwrap())
}

fn config(folder: &Path, key: &str) -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["config", "--get", key])
        .current_dir(folder)
        .output()
        .unwrap();

    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).unwrap().trim().to_owned())
}

#[tokio::test]
async fn a_same_repo_pull_request_gets_its_head_branch_and_tracks_it() {
    let world = PrWorld::start().await;
    let head = push_head(&world, "main", "first", true);
    let created = open(&world, ConversationId::new_v7(), &head).await;
    let folder = folder_of(&created);

    assert_eq!(git(&folder, &["branch", "--show-current"]), "feature");
    assert_eq!(
        config(&folder, "branch.feature.remote").as_deref(),
        Some("origin")
    );
    assert_eq!(
        config(&folder, "branch.feature.merge").as_deref(),
        Some("refs/heads/feature")
    );
}

#[tokio::test]
async fn a_head_that_is_not_a_branch_here_gets_a_named_fallback_and_no_upstream() {
    let world = PrWorld::start().await;
    let head = push_head(&world, "main", "first", false);
    let created = open(&world, ConversationId::new_v7(), &head).await;
    let folder = folder_of(&created);
    let branch = git(&folder, &["branch", "--show-current"]);

    assert_eq!(branch, "markhor/pr-12/feature");
    assert_eq!(config(&folder, &format!("branch.{branch}.merge")), None);
}

#[tokio::test]
async fn an_archived_pull_request_worktree_is_reused_and_moved_to_the_new_head() {
    let world = PrWorld::start().await;
    let first = push_head(&world, "main", "first", true);
    let chat = ConversationId::new_v7();
    let created = open(&world, chat, &first).await;
    let folder = folder_of(&created);

    archive(&world, chat).await;

    let second = push_head(&world, &first, "second", true);
    let again = open(&world, ConversationId::new_v7(), &second).await;

    assert_eq!(folder_of(&again), folder);
    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), second);
    assert_eq!(git(&folder, &["branch", "--show-current"]), "feature");
}

#[tokio::test]
async fn a_rewritten_head_resets_an_untouched_checkout_and_keeps_the_old_commit() {
    let world = PrWorld::start().await;
    let first = push_head(&world, "main", "first", true);
    let chat = ConversationId::new_v7();
    let created = open(&world, chat, &first).await;
    let folder = folder_of(&created);

    archive(&world, chat).await;

    let rewritten = push_head(&world, "main", "rewritten", true);

    open(&world, ConversationId::new_v7(), &rewritten).await;

    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), rewritten);
    assert_eq!(
        git(&folder, &["rev-parse", "refs/markhor/pre-refresh"]),
        first
    );
}

#[tokio::test]
async fn a_pull_request_open_in_another_chat_is_not_opened_twice() {
    let world = PrWorld::start().await;
    let head = push_head(&world, "main", "first", true);

    open(&world, ConversationId::new_v7(), &head).await;

    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": ConversationId::new_v7(), "head": head });
    let second = world.world.binary.client.post(&path, &body).await;

    assert_eq!(second.status, 409, "{}", second.body);
    assert_eq!(second.value()["error"], json!("git_busy"));
}

#[tokio::test]
async fn a_rewritten_head_never_discards_commits_made_in_the_worktree() {
    let world = PrWorld::start().await;
    let first = push_head(&world, "main", "first", true);
    let chat = ConversationId::new_v7();
    let created = open(&world, chat, &first).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("mine.txt"), "mine\n").unwrap();
    git(&folder, &["add", "mine.txt"]);
    git(&folder, &["commit", "-q", "-m", "mine"]);

    let mine = git(&folder, &["rev-parse", "HEAD"]);

    archive(&world, chat).await;

    let rewritten = push_head(&world, "main", "rewritten", true);

    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": ConversationId::new_v7(), "head": rewritten });
    let refused = world.world.binary.client.post(&path, &body).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.value()["error"], json!("git_busy"));
    assert!(
        refused.body.contains("commits of its own"),
        "{}",
        refused.body
    );
    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), mine);
}

#[tokio::test]
async fn a_retry_after_a_crash_adopts_the_checkout_it_already_made() {
    let world = PrWorld::start().await;
    let head = push_head(&world, "main", "first", false);
    let chat = ConversationId::new_v7();
    let repo = &world.world.repo;
    let folder = repo.join(".markhor-worktrees").join(chat.to_string());
    let branch = "markhor/pr-12/feature";

    git(
        repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            branch,
            folder.to_str().unwrap(),
            &head,
        ],
    );

    let created = open(&world, chat, &head).await;

    assert_eq!(folder_of(&created), folder);
    assert_eq!(git(&folder, &["branch", "--show-current"]), branch);
}

#[tokio::test]
async fn an_archived_worktree_in_use_by_another_chat_is_not_moved() {
    let world = PrWorld::start().await;
    let first = push_head(&world, "main", "first", true);
    let chat = ConversationId::new_v7();
    let created = open(&world, chat, &first).await;
    let folder = folder_of(&created);

    archive(&world, chat).await;

    let client = &world.world.binary.client;
    let tenant = json!({ "conversation_id": ConversationId::new_v7(), "cwd": folder });

    assert_eq!(client.post("/v1/conversations", &tenant).await.status, 201);

    let second = push_head(&world, &first, "second", true);
    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": ConversationId::new_v7(), "head": second });
    let refused = client.post(&path, &body).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.value()["error"], json!("git_busy"));
    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), first);
}

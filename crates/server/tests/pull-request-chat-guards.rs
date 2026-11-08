#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::pr_chat::{archive, folder_of, open, push_head};
use support::pull_requests::PrWorld;
use support::script_flow::{ended, runs, script, set_scripts};
use support::workspace::git;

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

fn crashed_checkout(world: &PrWorld, chat: ConversationId, at: &str) -> std::path::PathBuf {
    let repo = &world.world.repo;
    let folder = repo.join(".markhor-worktrees").join(chat.to_string());
    let args = [
        "worktree",
        "add",
        "-q",
        "-b",
        "markhor/pr-12/feature",
        folder.to_str().unwrap(),
        at,
    ];

    git(repo, &args);

    folder
}

#[tokio::test]
async fn a_retry_adopts_a_checkout_at_an_old_head_only_after_moving_it() {
    let world = PrWorld::start().await;
    let first = push_head(&world, "main", "first", false);
    let chat = ConversationId::new_v7();
    let folder = crashed_checkout(&world, chat, &first);
    let second = push_head(&world, &first, "second", false);

    open(&world, chat, &second).await;

    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), second);
}

#[tokio::test]
async fn a_retry_refuses_an_old_checkout_with_uncommitted_changes() {
    let world = PrWorld::start().await;
    let first = push_head(&world, "main", "first", false);
    let chat = ConversationId::new_v7();
    let folder = crashed_checkout(&world, chat, &first);
    let second = push_head(&world, &first, "second", false);

    std::fs::write(folder.join("pr-note.txt"), "mine\n").unwrap();

    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": chat, "head": second });
    let refused = world.world.binary.client.post(&path, &body).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), first);
}

#[tokio::test]
async fn a_retry_refuses_a_checkout_on_a_branch_that_is_not_the_pull_requests() {
    let world = PrWorld::start().await;
    let head = push_head(&world, "main", "first", false);
    let chat = ConversationId::new_v7();
    let repo = &world.world.repo;
    let folder = repo.join(".markhor-worktrees").join(chat.to_string());

    git(
        repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "unrelated",
            folder.to_str().unwrap(),
            "main",
        ],
    );

    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": chat, "head": head });
    let refused = world.world.binary.client.post(&path, &body).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(git(&folder, &["branch", "--show-current"]), "unrelated");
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

#[tokio::test]
async fn a_new_checkout_runs_setup_and_a_reused_one_does_not() {
    let world = PrWorld::start().await;
    let client = &world.world.binary.client;
    let setup = script("setup", "echo ready", 30);

    assert_eq!(
        set_scripts(client, world.project(), json!([setup]))
            .await
            .status,
        200
    );

    let first = push_head(&world, "main", "first", true);
    let chat = ConversationId::new_v7();
    let created = open(&world, chat, &first).await;
    let run = ended(client, chat, "setup").await;

    assert_eq!(run.output.trim(), "ready");

    archive(&world, chat).await;

    let second = push_head(&world, &first, "second", true);
    let again = ConversationId::new_v7();
    let reused = open(&world, again, &second).await;

    assert_eq!(folder_of(&reused), folder_of(&created));
    assert!(runs(client, again).await.is_empty());
}

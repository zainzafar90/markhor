#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::pull_requests::{NEXT_HEAD, PrWorld, view_json};
use support::workspace::git;

/* pr head exists only as refs/pull/12/head */
fn publish_pr_head(world: &PrWorld) -> String {
    let repo = &world.world.repo;
    let bare = world.world.bare.to_str().unwrap();

    git(repo, &["checkout", "-q", "-b", "feature"]);
    std::fs::write(repo.join("pr-note.txt"), "from the pr\n").unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", "pr work"]);

    let head = git(repo, &["rev-parse", "HEAD"]);

    git(
        repo,
        &["push", "-q", bare, &format!("{head}:refs/pull/12/head")],
    );
    git(repo, &["checkout", "-q", "main"]);
    world.write("view-12.json", &view_json(12, &head));

    head
}

async fn open(world: &PrWorld, chat: ConversationId, head: &str) -> support::client::HttpReply {
    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": chat, "head": head });

    world.world.binary.client.post(&path, &body).await
}

#[tokio::test]
async fn a_pull_request_opens_a_chat_in_a_new_worktree_on_its_head() {
    let world = PrWorld::start().await;
    let head = publish_pr_head(&world);
    let chat = ConversationId::new_v7();
    let reply = open(&world, chat, &head).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let created = reply.value();
    let folder = std::path::PathBuf::from(created["cwd"].as_str().unwrap());

    assert!(created["worktree_id"].is_string(), "{created}");
    assert_eq!(git(&folder, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        git(&folder, &["branch", "--show-current"]),
        "markhor/pr-12/feature"
    );
    assert!(folder.join("pr-note.txt").exists());

    let rename = format!(
        "/v1/worktrees/{}/rename-branch",
        created["worktree_id"].as_str().unwrap()
    );
    let client = &world.world.binary.client;
    let renamed = client.post(&rename, &json!({ "branch": "other" })).await;

    assert!(
        renamed.body.contains("has a pull request"),
        "{}",
        renamed.body
    );

    let again = open(&world, chat, &head).await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(again.value()["replayed"], json!(true));
}

#[tokio::test]
async fn a_head_that_moved_is_refused_before_anything_is_fetched_or_made() {
    let world = PrWorld::start().await;
    let head = publish_pr_head(&world);
    let reply = open(&world, ConversationId::new_v7(), NEXT_HEAD).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("pr_head_moved"));
    assert!(!world.world.repo.join(".markhor-worktrees").exists());
    assert_ne!(head, NEXT_HEAD);
}

#[tokio::test]
async fn a_fetched_head_that_differs_from_the_reported_one_is_refused() {
    let world = PrWorld::start().await;

    publish_pr_head(&world);
    world.write("view-12.json", &view_json(12, NEXT_HEAD));

    let reply = open(&world, ConversationId::new_v7(), NEXT_HEAD).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("pr_head_moved"));
    assert!(!world.world.repo.join(".markhor-worktrees").exists());
}

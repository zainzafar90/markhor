#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::git_actions::git_post;
use support::git_world::world;
use support::workspace::{error_code, git, new_chat, worktree_chat};

async fn branches(client: &Client, chat: ConversationId, q: &str) -> Value {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/git/branches?q={q}"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

#[tokio::test]
async fn new_branch_and_switch_move_the_project_folder() {
    let world = world().await;
    let client = &world.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;
    let made = git_post(client, chat, "branch", &json!({ "name": "feature/x" })).await;

    assert_eq!(made.status, 200, "{}", made.body);
    assert_eq!(git(&world.repo, &["branch", "--show-current"]), "feature/x");
    assert_eq!(
        branches(client, chat, "feat").await["branches"],
        json!(["feature/x"])
    );
    assert_eq!(
        branches(client, chat, "").await["current"],
        json!("feature/x")
    );

    let back = git_post(client, chat, "switch", &json!({ "name": "main" })).await;

    assert_eq!(
        (back.status, back.value()["done"].clone()),
        (200, json!(true))
    );
    assert_eq!(git(&world.repo, &["branch", "--show-current"]), "main");

    for name in ["nope", "-x", "@{-1}", "a b", ""] {
        let reply = git_post(client, chat, "switch", &json!({ "name": name })).await;

        assert_eq!(error_code(&reply), "invalid", "{name}: {}", reply.body);
    }
}

#[tokio::test]
async fn switch_on_a_dirty_tree_shows_gits_refusal_and_never_forces() {
    let world = world().await;
    let client = &world.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-q", "-b", "other"]);
    std::fs::write(world.repo.join("README.md"), "other\n").unwrap();
    git(&world.repo, &["commit", "-q", "-am", "other"]);
    git(&world.repo, &["checkout", "-q", "main"]);
    std::fs::write(world.repo.join("README.md"), "mine\n").unwrap();

    let reply = git_post(client, chat, "switch", &json!({ "name": "other" })).await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (502, "git_failed".to_owned())
    );
    assert!(
        reply.value()["detail"]
            .as_str()
            .unwrap()
            .contains("overwritten")
    );
    assert_eq!(git(&world.repo, &["branch", "--show-current"]), "main");
    assert_eq!(
        std::fs::read_to_string(world.repo.join("README.md")).unwrap(),
        "mine\n"
    );
}

#[tokio::test]
async fn a_worktree_chat_cannot_switch_and_the_branch_list_stops_at_200() {
    let world = world().await;
    let client = &world.client;
    let (chat, _) = worktree_chat(client, world.project).await;
    let reply = git_post(client, chat, "switch", &json!({ "name": "main" })).await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (422, "unsupported".to_owned())
    );

    for n in 0..205 {
        git(&world.repo, &["branch", &format!("b{n}")]);
    }

    let listed = branches(client, chat, "").await;

    assert_eq!(listed["branches"].as_array().unwrap().len(), 200);
    assert_eq!(listed["truncated"], json!(true));
}

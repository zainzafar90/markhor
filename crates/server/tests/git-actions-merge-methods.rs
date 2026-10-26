#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use zenro_contract::ids::ConversationId;

use support::git_actions::{GhWorld, git_post, merge_body, serve_with_gh};
use support::workspace::{error_code, worktree_chat};

const NO_SQUASH: &str = r#"{"nameWithOwner":"zain/site","mergeCommitAllowed":true,"squashMergeAllowed":false,"rebaseMergeAllowed":true}"#;
const ALL: &str = r#"{"nameWithOwner":"zain/site","mergeCommitAllowed":true,"squashMergeAllowed":true,"rebaseMergeAllowed":true}"#;
const NO_REBASE: &str = r#"{"nameWithOwner":"zain/site","mergeCommitAllowed":true,"squashMergeAllowed":true,"rebaseMergeAllowed":false}"#;

struct Setup {
    _dirs: (tempfile::TempDir, tempfile::TempDir),
    world: GhWorld,
}

async fn setup() -> Setup {
    let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(dirs.0.path(), dirs.1.path()).await;

    Setup { _dirs: dirs, world }
}

fn set_repo(world: &GhWorld, json: &str) {
    std::fs::write(world.gh.state.join("repo.json"), json).unwrap();
}

async fn chat_with_open_pr(world: &GhWorld) -> ConversationId {
    let client = &world.binary.client;
    let (chat, created) = worktree_chat(client, world.project).await;
    let folder: PathBuf = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();

    for action in ["commit", "push", "pr"] {
        let reply = git_post(client, chat, action, &json!({})).await;

        assert_eq!(reply.status, 200, "{action}: {}", reply.body);
    }

    chat
}

async fn options(world: &GhWorld, chat: ConversationId) -> Value {
    let url = format!("/v1/conversations/{chat}/git/merge-options");
    let reply = world.binary.client.get(&url).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

#[tokio::test]
async fn the_menu_lists_only_the_methods_the_repo_allows_and_defaults_to_the_first() {
    let setup = setup().await;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, NO_SQUASH);

    let listed = options(&setup.world, chat).await;

    assert_eq!(listed["allowed"], json!(["merge", "rebase"]));
    assert_eq!(listed["default"], json!("merge"));
}

#[tokio::test]
async fn squash_is_the_default_when_the_repo_allows_it_and_nothing_was_used_before() {
    let setup = setup().await;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("squash")
    );
}

#[tokio::test]
async fn a_merge_with_a_method_becomes_the_default_for_the_repo() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);

    let pin = merge_body(client, chat, json!({ "method": "rebase" })).await;
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert!(
        setup.world.gh.calls().contains("pr merge 7 --rebase"),
        "{}",
        setup.world.gh.calls()
    );
    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("rebase")
    );
}

#[tokio::test]
async fn a_remembered_method_the_repo_no_longer_allows_falls_back_to_squash() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);
    let pin = merge_body(client, chat, json!({ "method": "rebase" })).await;
    git_post(client, chat, "merge", &pin).await;
    set_repo(&setup.world, NO_REBASE);

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("squash")
    );
}

#[tokio::test]
async fn a_method_the_repo_stopped_allowing_is_refused_before_gh_merges() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, NO_SQUASH);

    let pin = merge_body(client, chat, json!({ "method": "squash" })).await;
    let refused = git_post(client, chat, "merge", &pin).await;

    assert_eq!(
        (refused.status, error_code(&refused)),
        (400, "invalid".to_owned()),
        "{}",
        refused.body
    );
    assert!(
        !setup.world.gh.calls().contains("pr merge"),
        "{}",
        setup.world.gh.calls()
    );
}

#[tokio::test]
async fn a_merge_without_a_method_uses_the_remembered_one() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let first = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);
    let pin = merge_body(client, first, json!({ "method": "rebase" })).await;
    git_post(client, first, "merge", &pin).await;

    let (second, created) = worktree_chat(client, setup.world.project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("b.txt"), "b\n").unwrap();
    std::fs::remove_file(setup.world.gh.state.join("pr.json")).unwrap();

    for action in ["commit", "push", "pr"] {
        git_post(client, second, action, &json!({})).await;
    }

    let pin = merge_body(client, second, json!({})).await;
    let merged = git_post(client, second, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    let calls = setup.world.gh.calls();
    let rebases = calls.matches("pr merge 7 --rebase").count();

    assert_eq!(rebases, 2, "{calls}");
}

#[tokio::test]
async fn a_logged_out_gh_names_the_host_that_runs_the_chat() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    let pin = merge_body(client, chat, json!({})).await;

    std::fs::write(setup.world.gh.state.join("logged-out"), "").unwrap();

    let merge = git_post(client, chat, "merge", &pin).await;
    let url = format!("/v1/conversations/{chat}/git/merge-options");
    let listed = client.get(&url).await;

    for reply in [merge, listed] {
        let message = reply.value()["message"].as_str().unwrap().to_owned();

        assert_eq!(error_code(&reply), "gh_logged_out", "{}", reply.body);
        assert!(
            message.starts_with("gh is not signed in on ") && !message.contains("this server"),
            "{message}"
        );
    }
}

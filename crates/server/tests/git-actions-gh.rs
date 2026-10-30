#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::git_actions::{GhWorld, git_post, merge_body, serve_with_config, serve_with_gh};
use support::workspace::{error_code, worktree_chat, worktrees};

const FAILING: &str = r#"{"number":7,"url":"https://github.com/zain/site/pull/7","state":"OPEN","isDraft":false,"statusCheckRollup":[{"status":"COMPLETED","conclusion":"FAILURE"}]}"#;

struct Setup {
    _dirs: (tempfile::TempDir, tempfile::TempDir),
    world: GhWorld,
}

async fn setup(gitconfig: Option<&str>) -> Setup {
    let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = match gitconfig {
        Some(config) => serve_with_config(dirs.0.path(), dirs.1.path(), config).await,
        None => serve_with_gh(dirs.0.path(), dirs.1.path()).await,
    };

    Setup { _dirs: dirs, world }
}

fn folder_of(created: &Value) -> PathBuf {
    Path::new(created["cwd"].as_str().unwrap()).to_path_buf()
}

async fn pushed_chat(world: &GhWorld) -> ConversationId {
    let client = &world.binary.client;
    let (chat, created) = worktree_chat(client, world.project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    for action in ["commit", "push"] {
        let reply = git_post(client, chat, action, &json!({})).await;

        assert_eq!(reply.status, 200, "{action}: {}", reply.body);
    }

    chat
}

#[tokio::test]
async fn open_pr_alone_needs_a_push_then_builds_its_body_and_says_nothing_to_do() {
    let setup = setup(None).await;
    let client = &setup.world.binary.client;
    let (chat, created) = worktree_chat(client, setup.world.project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();
    git_post(client, chat, "commit", &json!({})).await;

    let early = git_post(client, chat, "pr", &json!({})).await;

    assert_eq!(error_code(&early), "invalid", "{}", early.body);
    git_post(client, chat, "push", &json!({})).await;

    let opened = git_post(client, chat, "pr", &json!({})).await;

    assert_eq!(opened.status, 200, "{}", opened.body);
    assert_eq!(opened.value()["pr_number"], json!(7));
    assert_eq!(opened.value()["done"], json!(true));
    assert!(
        setup.world.gh.body().contains("- a.txt"),
        "{}",
        setup.world.gh.body()
    );
    assert_eq!(
        git_post(client, chat, "pr", &json!({})).await.value()["done"],
        json!(false)
    );
}

#[tokio::test]
async fn merge_asks_on_failing_checks_then_merges_and_marks_the_worktree_merged() {
    let setup = setup(None).await;
    let client = &setup.world.binary.client;
    let chat = pushed_chat(&setup.world).await;

    git_post(client, chat, "pr", &json!({})).await;
    let mut failing: Value = serde_json::from_str(FAILING).unwrap();
    let status = support::git_actions::git_status(client, chat).await;

    failing["headRefName"] = json!(status.branch.unwrap());
    failing["headRefOid"] = json!("a".repeat(40));
    setup.world.gh.set_pr(&failing.to_string());

    let pin = merge_body(client, chat, json!({})).await;
    let asked = git_post(client, chat, "merge", &pin).await;

    assert_eq!(
        (asked.status, error_code(&asked)),
        (409, "confirm_required".to_owned())
    );

    let pin = merge_body(client, chat, json!({ "confirmed": true })).await;
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert_eq!(merged.value()["done"], json!(true));
    assert!(
        setup.world.gh.calls().contains("pr merge 7 --squash"),
        "{}",
        setup.world.gh.calls()
    );

    let list = worktrees(client, setup.world.project).await;

    assert_eq!(list["worktrees"][0]["state"], json!("merged"));
}

#[tokio::test]
async fn a_logged_out_gh_reads_gh_logged_out_for_the_pr_step() {
    let setup = setup(None).await;
    let client = &setup.world.binary.client;
    let chat = pushed_chat(&setup.world).await;

    std::fs::write(setup.world.gh.state.join("logged-out"), "").unwrap();

    let reply = git_post(client, chat, "pr", &json!({})).await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (422, "gh_logged_out".to_owned())
    );
}

#[tokio::test]
async fn a_missing_git_identity_reads_git_identity_missing() {
    let config = "[user]\n\tuseConfigOnly = true\n";
    let setup = setup(Some(config)).await;
    let client = &setup.world.binary.client;
    let (chat, created) = worktree_chat(client, setup.world.project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    let reply = git_post(client, chat, "commit", &json!({})).await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (422, "git_identity_missing".to_owned()),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn a_gh_network_failure_does_not_read_as_no_pr_and_makes_none() {
    let setup = setup(None).await;
    let client = &setup.world.binary.client;
    let (chat, created) = worktree_chat(client, setup.world.project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();
    std::fs::write(setup.world.gh.state.join("view-fails"), "").unwrap();

    let reply = client
        .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
        .await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (502, "git_failed".to_owned()),
        "{}",
        reply.body
    );
    assert!(
        !setup.world.gh.calls().contains("pr create"),
        "{}",
        setup.world.gh.calls()
    );
}

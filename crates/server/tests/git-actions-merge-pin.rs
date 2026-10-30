#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::git_actions::{GhWorld, git_post, merge_body, serve_with_gh};
use support::workspace::{error_code, git, new_chat};

fn pr(number: u64, head: &str) -> Value {
    json!({
        "number": number, "url": format!("https://github.com/zain/site/pull/{number}"),
        "state": "OPEN", "isDraft": false, "headRefName": "feature",
        "headRefOid": head, "statusCheckRollup": [],
    })
}

async fn chat_on_feature(world: &GhWorld, shown: &Value) -> ConversationId {
    let (chat, _) = new_chat(&world.binary.client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "feature"]);
    world.gh.set_pr(&shown.to_string());

    chat
}

#[tokio::test]
async fn merge_refuses_a_pr_number_other_than_the_one_the_user_saw() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_on_feature(&world, &pr(7, &"a".repeat(40))).await;
    let mut pin = merge_body(&world.binary.client, chat, json!({})).await;

    pin["pr_number"] = json!(9);

    let merged = git_post(&world.binary.client, chat, "merge", &pin).await;

    assert_eq!(
        (merged.status, error_code(&merged)),
        (404, "pr_not_found".to_owned()),
        "{}",
        merged.body
    );
    assert!(!world.gh.calls().contains("pr merge"));
}

#[tokio::test]
async fn merge_refuses_a_head_that_moved_after_the_user_saw_it() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_on_feature(&world, &pr(7, &"a".repeat(40))).await;
    let pin = merge_body(&world.binary.client, chat, json!({})).await;

    world.gh.set_pr(&pr(7, &"b".repeat(40)).to_string());

    let merged = git_post(&world.binary.client, chat, "merge", &pin).await;

    assert_eq!(
        (merged.status, error_code(&merged)),
        (409, "pr_head_moved".to_owned()),
        "{}",
        merged.body
    );
    assert!(!world.gh.calls().contains("pr merge"));
}

#[tokio::test]
async fn merge_with_no_pr_on_the_branch_reads_pr_not_found() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let (chat, _) = new_chat(&world.binary.client, world.project, "in_folder").await;
    let pin = json!({ "pr_number": 7, "head": "a".repeat(40) });
    let merged = git_post(&world.binary.client, chat, "merge", &pin).await;

    assert_eq!(error_code(&merged), "pr_not_found", "{}", merged.body);
    assert!(!world.gh.calls().contains("pr merge"));
}

#[tokio::test]
async fn merge_pins_gh_to_the_head_the_user_saw() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_on_feature(&world, &pr(7, &"a".repeat(40))).await;
    let pin = merge_body(&world.binary.client, chat, json!({})).await;
    let merged = git_post(&world.binary.client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert!(
        world.gh.calls().contains(&format!(
            "pr merge 7 --squash --match-head-commit {}",
            "a".repeat(40)
        )),
        "{}",
        world.gh.calls()
    );
}

#[tokio::test]
async fn merge_without_the_pr_number_and_head_is_refused_before_gh_runs() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_on_feature(&world, &pr(7, &"a".repeat(40))).await;
    let merged = git_post(&world.binary.client, chat, "merge", &json!({})).await;

    assert_eq!(
        (merged.status, error_code(&merged)),
        (400, "invalid".to_owned()),
        "{}",
        merged.body
    );
    assert!(!world.gh.calls().contains("pr merge"));
}

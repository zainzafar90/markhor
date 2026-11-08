#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::git_actions::{GhWorld, git_post, merge_body, serve_with_gh};
use support::workspace::{error_code, git, new_chat};

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn pr(rollup: Value) -> String {
    json!({
        "number": 7, "url": "https://github.com/zain/site/pull/7",
        "state": "OPEN", "isDraft": false, "headRefName": "feature",
        "headRefOid": HEAD, "statusCheckRollup": rollup,
    })
    .to_string()
}

fn pending() -> Value {
    json!([{ "status": "IN_PROGRESS", "conclusion": "" }])
}

fn failing() -> Value {
    json!([{ "status": "COMPLETED", "conclusion": "FAILURE" }])
}

async fn chat_with(world: &GhWorld, rollup: Value) -> ConversationId {
    let (chat, _) = new_chat(&world.binary.client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "feature"]);
    world.gh.set_pr(&pr(rollup));

    chat
}

#[tokio::test]
async fn a_merge_confirmed_on_pending_checks_is_refused_once_they_fail() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_with(&world, pending()).await;
    let extra = json!({ "confirmed": true, "checks": "pending" });
    let body = merge_body(&world.binary.client, chat, extra).await;

    world.gh.set_pr(&pr(failing()));

    let refused = git_post(&world.binary.client, chat, "merge", &body).await;

    assert_eq!(
        (refused.status, error_code(&refused)),
        (409, "confirm_required".to_owned()),
        "{}",
        refused.body
    );
    assert!(!world.gh.calls().contains("pr merge"));
}

#[tokio::test]
async fn a_merge_confirmed_on_pending_checks_goes_through_while_they_stay_pending() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_with(&world, pending()).await;
    let extra = json!({ "confirmed": true, "checks": "pending" });
    let body = merge_body(&world.binary.client, chat, extra).await;
    let merged = git_post(&world.binary.client, chat, "merge", &body).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert!(world.gh.calls().contains("pr merge"));
}

#[tokio::test]
async fn a_confirmed_merge_without_checks_still_works() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let chat = chat_with(&world, failing()).await;
    let body = merge_body(&world.binary.client, chat, json!({ "confirmed": true })).await;
    let merged = git_post(&world.binary.client, chat, "merge", &body).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
}

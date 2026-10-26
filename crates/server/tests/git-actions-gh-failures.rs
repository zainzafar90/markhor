#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::{git_post, serve_with_gh};
use support::workspace::{error_code, git, new_chat};

#[tokio::test]
async fn a_gh_auth_network_failure_is_not_reported_as_signed_out() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    std::fs::write(world.gh.state.join("auth-fails"), "").unwrap();

    let reply = client
        .get(&format!("/v1/conversations/{chat}/git/merge-options"))
        .await;

    assert_eq!(error_code(&reply), "git_failed", "{}", reply.body);
    assert!(!reply.body.contains("run gh auth login"));
}

#[tokio::test]
async fn a_numeric_branch_is_looked_up_as_a_branch_instead_of_a_pr_number() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "123"]);
    world.gh.set_pr(
        &json!({
            "number": 7, "url": "https://github.com/zain/site/pull/7",
            "state": "OPEN", "isDraft": false, "headRefName": "123",
            "headRefOid": "a".repeat(40), "statusCheckRollup": [],
        })
        .to_string(),
    );
    std::fs::write(
        world.gh.state.join("numbered-pr.json"),
        json!({
            "number": 123, "url": "https://github.com/zain/site/pull/123",
            "state": "OPEN", "isDraft": false, "headRefName": "unrelated",
            "headRefOid": "b".repeat(40), "statusCheckRollup": [],
        })
        .to_string(),
    )
    .unwrap();

    let refreshed = git_post(client, chat, "refresh", &json!({})).await;

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(refreshed.value()["fetch"], "done");
    assert_eq!(refreshed.value()["pr"]["number"], 7);
}

#[tokio::test]
async fn numeric_branch_lookup_prefers_an_open_pr_over_a_newer_closed_pr() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "123"]);
    world.gh.set_pr(
        &json!({
            "number": 8, "url": "https://github.com/zain/site/pull/8",
            "state": "CLOSED", "isDraft": false, "headRefName": "123",
            "headRefOid": "a".repeat(40), "statusCheckRollup": [],
        })
        .to_string(),
    );
    std::fs::write(
        world.gh.state.join("open-pr.json"),
        json!({
            "number": 7, "url": "https://github.com/zain/site/pull/7",
            "state": "OPEN", "isDraft": false, "headRefName": "123",
            "headRefOid": "b".repeat(40), "statusCheckRollup": [],
        })
        .to_string(),
    )
    .unwrap();

    let refreshed = git_post(client, chat, "refresh", &json!({})).await;

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(refreshed.value()["pr"]["number"], 7);
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};

use support::git_actions::{git_post, git_status, merge_body, serve_with_gh};
use support::workspace::{error_code, git, new_chat, worktrees};

fn pr(branch: &str, number: u64) -> Value {
    json!({
        "number": number, "url": format!("https://github.com/zain/site/pull/{number}"),
        "state": "OPEN", "isDraft": false, "headRefName": branch,
        "headRefOid": "a".repeat(40), "statusCheckRollup": [],
    })
}

#[tokio::test]
async fn merge_uses_the_displayed_branch_instead_of_the_recorded_publish_branch() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    std::fs::write(world.repo.join("a.txt"), "a").unwrap();
    let published = client
        .post(
            &format!("/v1/conversations/{chat}/publish"),
            &json!({ "confirmed": true }),
        )
        .await;

    assert_eq!(published.status, 200, "{}", published.body);
    git(&world.repo, &["checkout", "-b", "different"]);
    std::fs::write(world.gh.state.join("view-branch"), "different").unwrap();
    std::fs::write(
        world.gh.state.join("branch-pr.json"),
        pr("different", 8).to_string(),
    )
    .unwrap();

    assert!(git_status(client, chat).await.pr.is_none());

    let refreshed = git_post(client, chat, "refresh", &json!({})).await;

    assert_eq!(refreshed.value()["pr"]["number"], 8);

    let pin = merge_body(client, chat, json!({})).await;
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert_eq!(merged.value()["pr_number"], 8);
    assert!(world.gh.calls().contains("pr merge 8 --squash"));
    assert_eq!(
        worktrees(client, world.project).await["worktrees"][0]["state"],
        "active"
    );
}

#[tokio::test]
async fn merge_refuses_a_head_that_advanced_after_checks_were_inspected() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "feature"]);
    world.gh.set_pr(&pr("feature", 7).to_string());
    std::fs::write(world.gh.state.join("advanced-head"), "b".repeat(40)).unwrap();

    let pin = json!({ "pr_number": 7, "head": "a".repeat(40) });
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(error_code(&merged), "git_failed", "{}", merged.body);
    let actual: Value =
        serde_json::from_str(&std::fs::read_to_string(world.gh.state.join("pr.json")).unwrap())
            .unwrap();

    assert_eq!(actual["state"], "OPEN");
    assert!(
        world
            .gh
            .calls()
            .contains(&format!("--match-head-commit {}", "a".repeat(40)))
    );
    assert_eq!(
        git_status(client, chat).await.branch.as_deref(),
        Some("feature")
    );
}

#[tokio::test]
async fn merge_without_a_host_head_is_refused_before_a_write() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;
    let mut missing = pr("main", 7);

    missing["headRefOid"] = Value::Null;
    world.gh.set_pr(&missing.to_string());

    let pin = json!({ "pr_number": 7, "head": "a".repeat(40) });
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(error_code(&merged), "git_failed", "{}", merged.body);
    assert!(!world.gh.calls().contains("pr merge"));
}

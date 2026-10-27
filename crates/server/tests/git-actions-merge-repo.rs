#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};

use support::git_actions::{git_post, merge_body, serve_with_gh};
use support::workspace::{error_code, git, new_chat};

fn pr(url: &str) -> Value {
    json!({
        "number": 7, "url": url, "state": "OPEN", "isDraft": false,
        "headRefName": "feature", "headRefOid": "a".repeat(40), "statusCheckRollup": [],
    })
}

#[tokio::test]
async fn every_gh_call_of_a_merge_names_the_projects_repository() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "feature"]);
    world
        .gh
        .set_pr(&pr("https://github.com/zain/site/pull/7").to_string());

    let pin = merge_body(client, chat, json!({})).await;
    let before = world.gh.calls().lines().count();
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);

    let calls = world.gh.calls();
    let during: Vec<&str> = calls.lines().skip(before).collect();

    for call in ["pr view feature", "repo view", "pr merge 7"] {
        assert!(
            during.iter().any(|line| line.contains(call)),
            "{call} never ran"
        );
    }

    for line in during
        .into_iter()
        .filter(|line| line.starts_with("gh pr ") || line.starts_with("gh repo "))
    {
        assert!(
            line.contains("--repo zain/site") || line.contains("repo view zain/site"),
            "gh left the repository to itself: {line}"
        );
    }
}

#[tokio::test]
async fn an_answer_for_another_repository_is_never_merged() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    git(&world.repo, &["checkout", "-b", "feature"]);
    world
        .gh
        .set_pr(&pr("https://github.com/other/site/pull/7").to_string());

    let pin = json!({ "pr_number": 7, "head": "a".repeat(40) });
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(error_code(&merged), "git_failed", "{}", merged.body);
    assert!(!world.gh.calls().contains("pr merge"));
}

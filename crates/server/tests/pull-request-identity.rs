#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_contract::pull_request_detail::PrPatchReply;
use serde_json::json;

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld, view_json};
use support::workspace::git;

const SKIPPED: [&str; 3] = ["gh api user", "gh api rate_limit", "gh auth"];

fn set_remote(world: &PrWorld, url: &str) {
    git(&world.world.repo, &["remote", "set-url", "origin", url]);
}

fn repo_lines(world: &PrWorld) -> Vec<String> {
    world
        .gh()
        .calls()
        .lines()
        .filter(|line| !SKIPPED.iter().any(|skip| line.starts_with(skip)))
        .map(str::to_owned)
        .collect()
}

#[tokio::test]
async fn every_pr_read_names_the_repo_from_the_remote_and_never_a_placeholder() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("?refresh=1").await;
    world.get("/12?refresh=1").await;
    world
        .get(&format!("/12/patch?path=src%2Ff0.ts&head={HEAD}"))
        .await;

    for kind in ["gh pr view", "gh pr list", "gh pr diff", "gh api graphql"] {
        assert!(world.calls_of(kind) > 0, "no {kind} call in the trace");
    }

    for line in repo_lines(&world) {
        let named = line.contains("--repo zain/site")
            || (line.contains("owner=zain") && line.contains("name=site"));

        assert!(named, "this call does not name the repo: {line}");
        assert!(
            !line.contains("{owner}") && !line.contains("{repo}"),
            "{line}"
        );
    }
}

#[tokio::test]
async fn an_inherited_gh_repo_never_reaches_gh() {
    let world = PrWorld::start_with_env(&[
        ("GH_REPO", Path::new("evil/other")),
        ("GH_HOST", Path::new("ghe.example.com")),
    ])
    .await;

    world.seed(12);

    let reply = world.get("/12?refresh=1").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(
        !world.gh().state.join("inherited-gh-repo.log").exists(),
        "gh ran with an inherited GH_REPO"
    );
}

#[tokio::test]
async fn a_remote_that_is_not_exactly_github_is_refused_before_any_gh_call() {
    let world = PrWorld::start().await;

    world.seed(12);

    for url in [
        "https://bitbucket.org/zain/site.git",
        "https://github.com.evil.example/zain/site.git",
        "https://evil.example/github.com/zain/site.git",
        "git@github.com.evil.example:zain/site.git",
        "https://github.com:8443/zain/site.git",
        "https://github.com/zain",
    ] {
        set_remote(&world, url);

        let reply = world.get("/12?refresh=1").await;

        assert_eq!(reply.status, 400, "{url}: {}", reply.body);
        assert!(reply.body.contains("GitHub"), "{url}: {}", reply.body);
    }

    assert_eq!(world.calls_of("gh pr"), 0);
}

#[tokio::test]
async fn the_usual_github_remote_spellings_all_name_the_same_repo() {
    let world = PrWorld::start().await;

    world.seed(12);

    for url in [
        "git@github.com:zain/site.git",
        "ssh://git@github.com/zain/site.git",
        "https://ghp_token123@github.com/zain/site",
    ] {
        set_remote(&world, url);

        let reply = world.get("/12?refresh=1").await;

        assert_eq!(reply.status, 200, "{url}: {}", reply.body);
    }

    assert!(world.calls_of("--repo zain/site") >= 3);
}

#[tokio::test]
async fn a_changed_remote_never_serves_the_old_repos_cached_read() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;

    let before = world.calls_of("gh pr view 12");

    set_remote(&world, "https://github.com/other/site.git");
    world.write(
        "view-12.json",
        &view_json(12, HEAD).replace("zain/site", "other/site"),
    );

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(
        world.calls_of("gh pr view 12") > before,
        "served from cache"
    );
    assert!(world.calls_of("--repo other/site") >= 1);
}

#[tokio::test]
async fn a_pr_that_belongs_to_another_repo_than_the_remote_is_not_shown() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "view-12.json",
        &view_json(12, HEAD).replace("zain/site", "evil/other"),
    );

    let reply = world.get("/12?refresh=1").await;

    assert_ne!(reply.status, 200, "{}", reply.body);
    assert!(!reply.body.contains("evil/other"));
}

#[tokio::test]
async fn writes_name_the_repo_on_every_gh_call() {
    let world = PrWorld::start().await;

    world.seed(12);

    let comment = write_body(12, HEAD, json!({ "kind": "comment", "body": "hi" }));
    let ready = write_body(12, HEAD, json!({ "kind": "ready", "ready": true }));

    for body in [comment, ready] {
        let reply = world.send_write(&body).await;

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    assert_eq!(
        world.writes(),
        vec![
            "gh pr comment 12 --body-file - --repo zain/site",
            "gh pr ready 12 --repo zain/site"
        ]
    );
}

#[tokio::test]
async fn the_patch_reply_carries_the_repo_of_the_remote() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = world
        .get(&format!("/12/patch?path=src%2Ff0.ts&head={HEAD}"))
        .await;
    let patch: PrPatchReply = reply.json();

    assert_eq!(patch.repo, "zain/site");
}

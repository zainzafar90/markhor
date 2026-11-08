#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_detail::PrDetail;
use serde_json::json;

use support::pull_requests::{HEAD, PrWorld, view_json};

const RESET: &str = r#"{"resources":{"core":{"reset":1793006100},"graphql":{"reset":1793006100}}}"#;

#[tokio::test]
async fn a_signed_out_gh_is_gh_logged_out_and_names_the_machine() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "fail-view",
        "To get started with GitHub CLI, please run:  gh auth login",
    );

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 422, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_logged_out"));
    assert!(
        reply.body.contains("gh is not signed in on"),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn a_rate_limit_is_gh_rate_limited_with_the_hosts_reset_time() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("rate-limited", "");
    world.write("rate-limit.json", RESET);

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 429, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_rate_limited"));
    assert_eq!(reply.value()["reset_at"], json!("2026-10-26T09:15:00Z"));
}

#[tokio::test]
async fn refresh_is_not_blocked_after_a_rate_limit_lifts() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("rate-limited", "");

    assert_eq!(world.get("/12").await.status, 429);

    std::fs::remove_file(world.gh().state.join("rate-limited")).unwrap();

    assert_eq!(world.get("/12?refresh=1").await.status, 200);
}

#[tokio::test]
async fn a_pr_gh_cannot_find_is_pr_not_found() {
    let world = PrWorld::start().await;

    let reply = world.get("/99").await;

    assert_eq!(reply.status, 404, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("pr_not_found"));
}

#[tokio::test]
async fn a_machine_without_gh_is_gh_missing() {
    let bin = tempfile::tempdir().unwrap();

    std::os::unix::fs::symlink("/usr/bin/git", bin.path().join("git")).unwrap();

    let world = PrWorld::start_with_env(&[("PATH", bin.path())]).await;

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 422, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_missing"));
}

#[tokio::test]
async fn a_gh_that_hangs_is_gh_timeout_after_the_deadline() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("latency", "20");

    let started = std::time::Instant::now();
    let reply = world.get_patient("/12").await;

    assert_eq!(reply.status, 504, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_timeout"));
    assert!(started.elapsed().as_secs() < 25);
}

#[tokio::test]
async fn a_patch_read_of_slow_calls_is_gh_timeout_after_one_deadline() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("latency", "8");

    let path = format!("/12/patch?path=src%2Ff0.ts&head={HEAD}");
    let started = std::time::Instant::now();
    let reply = world.get_patient(&path).await;

    assert_eq!(reply.status, 504, "{}", reply.body);
    assert!(started.elapsed().as_secs() < 20);
}

#[tokio::test]
async fn raw_stderr_never_reaches_the_client() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "fail-view",
        "boom https://zain:ghp_SECRETTOKEN123456@github.com/x ghp_SECRETTOKEN123456",
    );

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 502, "{}", reply.body);
    assert!(!reply.body.contains("SECRET"), "{}", reply.body);
    assert!(!reply.body.contains("boom"), "{}", reply.body);
}

#[tokio::test]
async fn output_over_the_cap_is_an_unreadable_read_not_a_huge_reply() {
    let world = PrWorld::start().await;
    let big = view_json(12, HEAD).replace("Adds a share sheet.", &"x".repeat(5 * 1024 * 1024));

    world.seed(12);
    world.write("view-12.json", &big);

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 502, "{}", reply.body);
    assert!(reply.body.len() < 1024);
}

#[tokio::test]
async fn a_token_straddling_the_body_cut_is_redacted_before_the_cut() {
    let world = PrWorld::start().await;
    let body = format!("{}ghp_abcdefghijkl1234", "x".repeat(64 * 1024 - 6));

    world.seed(12);
    world.write(
        "view-12.json",
        &view_json(12, HEAD).replace("Adds a share sheet.", &body),
    );

    let detail: PrDetail = world.get("/12").await.json();

    assert!(!detail.header.body.contains("ghp_"));
    assert!(!detail.header.body.contains("abcdef"));
}

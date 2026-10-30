#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Request, header};

use super::upstream_request;

#[test]
fn proxy_keeps_the_summary_opt_in_on_every_accept_value() {
    let browser = Request::builder()
        .uri("/v1/peers/mac/v1/conversations")
        .header(header::ACCEPT, "text/plain")
        .header(header::ACCEPT, "application/json; markhor-summary=1")
        .body(Body::empty())
        .unwrap();
    let upstream = upstream_request(browser, "http://mac.test/v1/conversations", "peer").unwrap();
    let seen: Vec<_> = upstream.headers().get_all(header::ACCEPT).iter().collect();

    assert_eq!(seen.len(), 2);
    assert!(
        seen.iter()
            .any(|value| *value == "application/json; markhor-summary=1")
    );
}

#[test]
fn proxy_forwards_the_old_zenro_capability_header() {
    let browser = Request::builder()
        .uri("/v1/peers/mac/v1/events?after=0")
        .header("x-zenro-worktrees", "1")
        .body(Body::empty())
        .unwrap();
    let upstream = upstream_request(browser, "http://mac.test/v1/events?after=0", "peer").unwrap();

    assert_eq!(upstream.headers().get("x-zenro-worktrees").unwrap(), "1");
}

#[test]
fn proxy_forwards_wire_capability_and_replaces_browser_credentials() {
    let browser = Request::builder()
        .uri("/v1/peers/mac/v1/events?after=0")
        .header("x-markhor-worktrees", "1")
        .header(header::AUTHORIZATION, "Bearer browser")
        .body(Body::empty())
        .unwrap();
    let upstream = upstream_request(browser, "http://mac.test/v1/events?after=0", "peer").unwrap();

    assert_eq!(upstream.headers().get("x-markhor-worktrees").unwrap(), "1");
    assert_eq!(
        upstream.headers().get(header::AUTHORIZATION).unwrap(),
        "Bearer peer"
    );
}

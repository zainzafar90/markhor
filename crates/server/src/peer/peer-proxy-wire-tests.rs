#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Request, header};

use super::upstream_request;

#[test]
fn proxy_forwards_wire_capability_and_replaces_browser_credentials() {
    let browser = Request::builder()
        .uri("/v1/peers/mac/v1/events?after=0")
        .header("x-zenro-worktrees", "1")
        .header(header::AUTHORIZATION, "Bearer browser")
        .body(Body::empty())
        .unwrap();
    let upstream = upstream_request(browser, "http://mac.test/v1/events?after=0", "peer").unwrap();

    assert_eq!(upstream.headers().get("x-zenro-worktrees").unwrap(), "1");
    assert_eq!(
        upstream.headers().get(header::AUTHORIZATION).unwrap(),
        "Bearer peer"
    );
}

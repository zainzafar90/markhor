#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Request, header};

use markhor_contract::attachment::MAX_CHUNK_BYTES;
use markhor_contract::ids::EnvironmentId;

use super::{admit_chunk, upstream_request};
use crate::attachment::budget::UploadBudget;
use crate::http::attachment_budget_gate::UploadGate;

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

fn put(path: &str, bytes: usize) -> Request<Body> {
    Request::builder()
        .method("PUT")
        .uri(path)
        .body(Body::from(vec![0u8; bytes]))
        .unwrap()
}

fn gate() -> UploadGate {
    UploadGate::new(UploadBudget::new(), EnvironmentId::new_v7())
}

#[tokio::test]
async fn a_chunk_through_the_hub_is_bounded_and_holds_budget() {
    let path = "/v1/peers/mac/v1/attachments/a1/content?offset=0";
    let over = admit_chunk(&gate(), put(path, MAX_CHUNK_BYTES + 1)).await;

    assert_eq!(over.err().unwrap().status(), 413);
    let (_, hold) = admit_chunk(&gate(), put(path, 8)).await.unwrap();

    assert!(hold.is_some());

    let other = "/v1/peers/mac/v1/conversations/c1/commands";
    let (_, hold) = admit_chunk(&gate(), put(other, MAX_CHUNK_BYTES + 1))
        .await
        .unwrap();

    assert!(hold.is_none());
}

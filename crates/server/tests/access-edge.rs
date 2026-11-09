#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::client::Client;
use support::flow::head;
use support::server::TestServer;

const DEV_ORIGIN: &str = "http://localhost:5173";

#[tokio::test]
async fn every_api_route_needs_the_bearer_token() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let anonymous = server.anonymous();
    let wrong = Client {
        addr: server.addr,
        token: Some("0".repeat(64)),
        prefix: String::new(),
    };
    let body = json!({ "conversation_id": ConversationId::new_v7() });

    for reply in [
        anonymous.get("/v1/environment").await,
        anonymous.get("/v1/events?after=0").await,
        anonymous.post("/v1/conversations", &body).await,
        wrong.get("/v1/conversations").await,
    ] {
        let error: ErrorReply = reply.json();

        assert_eq!(reply.status, 401);
        assert_eq!(error.error, ErrorCode::Unauthorized);
        assert_eq!(error.environment_id, None);
    }

    assert_eq!(
        server.client().get("/v1/conversations").await.value()["conversations"],
        json!([])
    );
}

#[tokio::test]
async fn cors_grants_only_the_exact_dev_origin() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start_with(
        dir.path(),
        FakeAdapter::new(Barriers::new()),
        vec![DEV_ORIGIN],
        None,
    );
    let client = server.anonymous();
    let preflight = |origin: &'static str| {
        let client = client.clone();

        async move {
            let headers = [
                ("Origin", origin),
                ("Access-Control-Request-Method", "POST"),
                (
                    "Access-Control-Request-Headers",
                    "authorization,content-type",
                ),
            ];

            client
                .send("OPTIONS", "/v1/conversations", &headers, None)
                .await
        }
    };

    let allowed = preflight(DEV_ORIGIN).await;
    let denied = preflight("http://evil.example").await;
    let prefix = preflight("http://localhost:51730").await;

    assert_eq!(
        allowed.header("access-control-allow-origin"),
        Some(DEV_ORIGIN)
    );
    assert!(
        allowed
            .header("access-control-allow-headers")
            .unwrap()
            .contains("authorization")
    );
    assert_eq!(denied.header("access-control-allow-origin"), None);
    assert_eq!(prefix.header("access-control-allow-origin"), None);

    let authed = server.client();
    let simple = authed
        .send(
            "GET",
            "/v1/environment",
            &[("Origin", "http://evil.example")],
            None,
        )
        .await;

    assert_eq!(simple.header("access-control-allow-origin"), None);
}

#[tokio::test]
async fn mutations_are_limited_to_120_per_minute_with_retry_after() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let missing = ConversationId::new_v7();
    let path = format!("/v1/conversations/{missing}/queue/resume");

    let mut admitted = 0;

    while client.post(&path, &json!({})).await.status == 404 {
        admitted += 1;
        assert!(admitted < 200, "limit never applied");
    }

    assert!(admitted >= 120, "burst of 120 is allowed, got {admitted}");

    let before = head(&client).await;
    let limited = client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": ConversationId::new_v7() }),
        )
        .await;
    let retry_after: u64 = limited.header("retry-after").unwrap().parse().unwrap();

    assert_eq!(limited.status, 429);
    assert_eq!(limited.json::<ErrorReply>().error, ErrorCode::RateLimited);
    assert!(retry_after >= 1);
    assert_eq!(head(&client).await, before, "nothing stored when limited");
    assert_eq!(
        client.get("/v1/conversations").await.status,
        200,
        "reads are not limited"
    );
}

#[tokio::test]
async fn web_dir_is_served_with_spa_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let web = tempfile::tempdir().unwrap();

    std::fs::write(
        web.path().join("index.html"),
        "<!doctype html><title>markhor</title>",
    )
    .unwrap();
    std::fs::write(web.path().join("app.js"), "console.log(1)").unwrap();

    let server = TestServer::start_with(
        dir.path(),
        FakeAdapter::new(Barriers::new()),
        vec![],
        Some(web.path()),
    );
    let client = server.anonymous();

    assert!(
        client
            .get("/")
            .await
            .body
            .contains("<title>markhor</title>")
    );
    assert!(
        client
            .get("/c/some-conversation")
            .await
            .body
            .contains("<title>markhor</title>")
    );
    assert_eq!(client.get("/app.js").await.body, "console.log(1)");

    let unknown_api = server.client().get("/v1/nope").await;

    assert_eq!(unknown_api.status, 404);
    assert_eq!(unknown_api.json::<ErrorReply>().error, ErrorCode::NotFound);
}

#[tokio::test]
async fn web_dir_serves_precompressed_siblings() {
    let dir = tempfile::tempdir().unwrap();
    let web = tempfile::tempdir().unwrap();

    std::fs::write(web.path().join("index.html"), "plain").unwrap();
    std::fs::write(web.path().join("app.js"), "plain").unwrap();
    std::fs::write(web.path().join("app.js.br"), "brotli").unwrap();
    std::fs::write(web.path().join("app.js.gz"), "gzip").unwrap();

    let server = TestServer::start_with(
        dir.path(),
        FakeAdapter::new(Barriers::new()),
        vec![],
        Some(web.path()),
    );
    let client = server.anonymous();
    let brotli = client
        .send("GET", "/app.js", &[("Accept-Encoding", "br, gzip")], None)
        .await;
    let gzip = client
        .send("GET", "/app.js", &[("Accept-Encoding", "gzip")], None)
        .await;
    let plain = client
        .send("GET", "/app.js", &[("Accept-Encoding", "identity")], None)
        .await;

    assert_eq!(brotli.body, "brotli");
    assert_eq!(brotli.header("content-encoding"), Some("br"));
    assert_eq!(gzip.body, "gzip");
    assert_eq!(gzip.header("content-encoding"), Some("gzip"));
    assert_eq!(plain.body, "plain");
    assert_eq!(plain.header("content-encoding"), None);
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;

/* any local process can send these through loopback */
const FORGED: &[(&str, &str)] = &[
    ("X-Forwarded-For", "127.0.0.1"),
    ("Forwarded", "for=127.0.0.1"),
    ("X-Real-IP", "127.0.0.1"),
    ("Tailscale-User-Login", "owner@example.com"),
];

#[tokio::test]
async fn forged_forwarded_headers_neither_authorise_nor_reset_limits() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let anonymous = server.anonymous();
    let claim = json!({ "code": "not-a-code" }).to_string();

    let read = anonymous.send("GET", "/v1/environment", FORGED, None).await;
    assert_eq!(read.status, 401);

    let mut limited = false;

    for _ in 0..1000 {
        let reply = anonymous.send("POST", "/v1/pair", &[], Some(&claim)).await;

        if reply.status == 429 {
            limited = true;
            break;
        }
    }

    assert!(limited, "the pair limit never applied");

    let forged = anonymous
        .send("POST", "/v1/pair", FORGED, Some(&claim))
        .await;
    assert_eq!(forged.status, 429);
}

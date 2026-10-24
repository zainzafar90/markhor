//! Real (non-preflight) requests from a disallowed origin get no CORS grant
//! and no storage effect, even with a valid bearer token. Non-browser
//! clients that send no Origin keep working.

mod support;

use serde_json::{Value, json};
use support::http::*;
use support::*;

fn body(id: &str, text: &str) -> Value {
    json!({ "command_id": id, "kind": "queue_next", "text": text })
}

#[tokio::test]
async fn disallowed_origin_real_request_has_no_grant_or_effect() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    for origin in ["https://evil.example", "http://localhost:5173", "null"] {
        let mut req = Req::post(commands_path(CONV), MAC_TOKEN, &body("x-1", "hi"));
        req.origin = Some(origin);
        let reply = send_full(server.addr, &req).await;
        assert_eq!(reply.status, 403, "{origin}");
        assert_eq!(reply.body["error"], json!("origin_rejected"));
        assert!(
            reply
                .header_values("access-control-allow-origin")
                .is_empty()
        );
    }
    assert_eq!(counts(&store), (0, 0, 0));

    // Non-browser clients send no Origin: no grant, but Vary is still set.
    let plain = Req::post(commands_path(CONV), MAC_TOKEN, &body("x-1", "hi"));
    let reply = send_full(server.addr, &plain).await;
    assert_eq!(reply.status, 201);
    assert!(
        reply
            .header_values("access-control-allow-origin")
            .is_empty()
    );
    assert!(
        reply
            .header_values("vary")
            .iter()
            .any(|v| v.contains("Origin"))
    );
    server.stop().await;
}

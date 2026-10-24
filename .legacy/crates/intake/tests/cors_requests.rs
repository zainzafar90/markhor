//! Real authenticated requests from the allowed browser origin. Success and
//! error replies carry the exact Access-Control-Allow-Origin so the page can
//! read real outcomes. Disallowed-origin real requests: cors_denials.rs.

mod support;

use serde_json::{Value, json};
use support::http::*;
use support::*;

fn body(id: &str, text: &str) -> Value {
    json!({ "command_id": id, "kind": "queue_next", "text": text })
}

fn from_origin(mut req: Req<'_>) -> Req<'_> {
    req.origin = Some(ORIGIN);
    req
}

fn assert_granted(reply: &Reply) {
    assert_eq!(reply.header_values("access-control-allow-origin"), [ORIGIN]);
    assert!(
        reply
            .header_values("vary")
            .iter()
            .any(|v| v.contains("Origin"))
    );
    assert!(
        reply
            .header_values("access-control-allow-credentials")
            .is_empty()
    );
}

#[tokio::test]
async fn browser_send_retry_query_and_ordering_under_cors() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let addr = server.addr;
    let post =
        |id, text, token| from_origin(Req::post(commands_path(CONV), token, &body(id, text)));

    let first = send_full(addr, &post("c-1", "hello", MAC_TOKEN)).await;
    assert_eq!(
        (first.status, &first.body["replayed"]),
        (201, &json!(false))
    );
    assert_granted(&first);

    // A retry with the same identity (e.g. after a lost reply) gets the
    // original frozen receipt, still readable cross-origin.
    let retry = send_full(addr, &post("c-1", "hello", MAC_TOKEN)).await;
    assert_eq!((retry.status, &retry.body["replayed"]), (200, &json!(true)));
    assert_eq!(retry.body["receipt"], first.body["receipt"]);
    assert_granted(&retry);

    let query = send_full(
        addr,
        &from_origin(Req::get("/v1/commands/c-1", PHONE_TOKEN)),
    )
    .await;
    assert_eq!(query.status, 200);
    assert_eq!(query.body["receipt"], first.body["receipt"]);
    assert_eq!(query.body["status"], json!("queued"));
    assert_granted(&query);

    // Same ID with a changed payload: 409, original preserved.
    let changed = send_full(addr, &post("c-1", "changed", MAC_TOKEN)).await;
    assert_eq!(changed.status, 409);
    assert_eq!(changed.body["error"], json!("command_id_conflict"));
    assert_granted(&changed);

    // Concurrent distinct browser sends are both accepted, in server order.
    let (mac, phone) = (
        post("c-mac", "next", MAC_TOKEN),
        post("c-phone", "next", PHONE_TOKEN),
    );
    let (a, b) = tokio::join!(send_full(addr, &mac), send_full(addr, &phone));
    assert_eq!((a.status, b.status), (201, 201));
    let mut positions = [
        a.body["receipt"]["queue_position"].as_i64(),
        b.body["receipt"]["queue_position"].as_i64(),
    ];
    positions.sort();
    assert_eq!(positions, [Some(2), Some(3)]);

    let queue_path = format!("/v1/conversations/{CONV}/queue");
    let queue = send_full(addr, &from_origin(Req::get(queue_path, MAC_TOKEN))).await;
    assert_eq!(queue.body["entries"].as_array().unwrap().len(), 3);
    assert_granted(&queue);
    assert_eq!(counts(&store), (3, 3, 3));
    server.stop().await;
}

#[tokio::test]
async fn error_replies_to_allowed_origin_carry_cors_headers() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let cmds = commands_path(CONV);

    let mut no_token = from_origin(Req::post(&cmds, "", &body("e-1", "x")));
    no_token.token = None;
    let mut bad_media = from_origin(Req::post(&cmds, MAC_TOKEN, &body("e-2", "x")));
    bad_media.content_type = "text/plain";
    let mut wrong_method = from_origin(Req::get("/v1/commands/e-1", MAC_TOKEN));
    wrong_method.method = "DELETE";
    let cases = [
        (no_token, 401),
        (
            from_origin(Req::post(&cmds, MAC_TOKEN, &json!({ "kind": 1 }))),
            400,
        ),
        (bad_media, 415),
        (
            from_origin(Req::post(
                &cmds,
                MAC_TOKEN,
                &json!({ "command_id": "e-3", "kind": "steer", "text": "x" }),
            )),
            422,
        ),
        (
            from_origin(Req::post(
                commands_path("conv-missing"),
                MAC_TOKEN,
                &body("e-4", "x"),
            )),
            404,
        ),
        (
            from_origin(Req::get("/v1/commands/never-accepted", MAC_TOKEN)),
            404,
        ),
        (from_origin(Req::get("/v1/not-a-route", MAC_TOKEN)), 404),
        (wrong_method, 405),
    ];
    for (req, expected) in &cases {
        let reply = send_full(server.addr, req).await;
        assert_eq!(reply.status, *expected, "{} {}", req.method, req.path);
        assert_granted(&reply);
    }
    assert_eq!(counts(&store), (0, 0, 0));
    server.stop().await;
}

#[tokio::test]
async fn oversized_body_from_allowed_origin_is_413_with_grant() {
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    use zenro_intake::http::router;

    let (_dir, store) = temp_store();
    let app = router(test_state(store.clone()));
    let request = Request::post(commands_path(CONV))
        .header("origin", ORIGIN)
        .header("authorization", format!("Bearer {MAC_TOKEN}"))
        .header("content-type", "application/json")
        .body(Body::from(body("big", &"x".repeat(70 * 1024)).to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), 413);
    assert_eq!(response.headers()["access-control-allow-origin"], ORIGIN);
    assert_eq!(counts(&store), (0, 0, 0));
}

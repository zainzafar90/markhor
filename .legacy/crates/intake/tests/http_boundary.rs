//! Loopback HTTP boundary validation: authentication, spoofed device_id,
//! origin, schema, media type, body size and loopback-only binding. Every
//! rejection must leave storage untouched.

mod support;

use serde_json::{Value, json};
use support::http::*;
use support::*;

fn body(id: &str, text: &str) -> Value {
    json!({ "command_id": id, "kind": "queue_next", "text": text })
}

#[tokio::test]
async fn submitted_device_id_cannot_authorize() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let path = commands_path(CONV);
    let claimed =
        json!({ "command_id": "c1", "kind": "queue_next", "text": "hi", "device_id": "phone" });

    let mut anonymous = Req::post(&path, "", &claimed);
    anonymous.token = None;
    assert_eq!(send(server.addr, &anonymous).await.0, 401);
    assert_eq!(
        send(
            server.addr,
            &Req::post(&path, "wrong-token-wrong-token-wrong-token", &claimed)
        )
        .await
        .0,
        401
    );
    let (status, err) = send(server.addr, &Req::post(&path, MAC_TOKEN, &claimed)).await;
    assert_eq!(
        (status, err["error"].as_str()),
        (403, Some("device_mismatch"))
    );
    assert_eq!(
        send(server.addr, &Req::get("/v1/commands/c1", "")).await.0,
        401
    );
    assert_eq!(counts(&store), (0, 0, 0));

    let (status, ok) = send(server.addr, &Req::post(&path, PHONE_TOKEN, &claimed)).await;
    assert_eq!(
        (status, ok["receipt"]["origin_device"].as_str()),
        (201, Some("phone"))
    );
    server.stop().await;
}

#[tokio::test]
async fn origin_schema_size_and_media_type_are_validated_before_storage() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let path = commands_path(CONV);

    let mut evil = Req::post(&path, MAC_TOKEN, &body("c1", "hi"));
    evil.origin = Some("https://evil.example");
    assert_eq!(send(server.addr, &evil).await.0, 403);

    let cases = [
        (json!({ "command_id": "c1", "kind": "queue_next" }), 400),
        (
            json!({ "command_id": "c1", "kind": "queue_next", "text": "hi", "admin": true }),
            400,
        ),
        (
            json!({ "command_id": "c1", "kind": "teleport", "text": "hi" }),
            400,
        ),
        (
            json!({ "command_id": "bad id!", "kind": "queue_next", "text": "hi" }),
            400,
        ),
        (
            json!({ "command_id": "c1", "kind": "queue_next", "text": "   " }),
            400,
        ),
        (
            json!({ "command_id": "c1", "kind": "steer", "text": "hi", "expected_run_id": "r1" }),
            422,
        ),
        (
            json!({ "command_id": "c1", "kind": "interrupt", "text": "stop" }),
            422,
        ),
    ];
    for (payload, expected) in cases {
        let (status, err) = send(server.addr, &Req::post(&path, MAC_TOKEN, &payload)).await;
        assert_eq!(status, expected, "{payload}");
        assert_eq!(err["acknowledged"], json!(false));
    }
    let mut text = Req::post(&path, MAC_TOKEN, &body("c1", "hi"));
    text.content_type = "text/plain";
    assert_eq!(send(server.addr, &text).await.0, 415);
    assert_eq!(counts(&store), (0, 0, 0));

    let mut good = Req::post(&path, MAC_TOKEN, &body("c1", "hi"));
    good.origin = Some(ORIGIN);
    assert_eq!(send(server.addr, &good).await.0, 201);
    server.stop().await;
}

#[tokio::test]
async fn oversized_body_is_rejected_without_storage() {
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    use zenro_intake::http::{AppState, Auth, router};

    let (_dir, store) = temp_store();
    let auth = Auth::new([("mac", MAC_TOKEN)]).unwrap();
    let app = router(AppState::new(store.clone(), auth, vec![]));
    let huge = body("c1", &"x".repeat(70 * 1024)).to_string();
    let request = Request::post(commands_path(CONV))
        .header("authorization", format!("Bearer {MAC_TOKEN}"))
        .header("content-type", "application/json")
        .body(Body::from(huge))
        .unwrap();
    assert_eq!(app.oneshot(request).await.unwrap().status(), 413);
    assert_eq!(counts(&store), (0, 0, 0));
}

#[tokio::test]
async fn server_refuses_non_loopback_bind() {
    let err = zenro_intake::http::bind_loopback("0.0.0.0:0".parse().unwrap())
        .await
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
}

//! Command identity over the loopback HTTP boundary: a reply lost after a
//! proven commit, dropped connections, cross-device retries and control
//! kinds reusing an accepted ID.

mod support;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::Request;
use axum::http::{Method, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use support::http::*;
use support::*;
use zenro_intake::http::router;

fn body(id: &str, text: &str) -> Value {
    json!({ "command_id": id, "kind": "queue_next", "text": text })
}

type Captured = Arc<Mutex<Option<(u16, Value)>>>;

/// Test-only outer layer: lets the real handler finish (and therefore
/// commit), records what it would have replied, then loses that reply the
/// way a broken proxy or transport would. Only the first POST is lost.
fn lose_first_post_reply(store: zenro_intake::Store, captured: Captured) -> axum::Router {
    let armed = Arc::new(AtomicBool::new(true));
    router(test_state(store)).layer(from_fn(move |req: Request, next: Next| {
        let (armed, captured) = (armed.clone(), captured.clone());
        async move {
            let is_post = req.method() == Method::POST;
            let response: Response = next.run(req).await;
            if is_post && armed.swap(false, Ordering::SeqCst) {
                let status = response.status().as_u16();
                let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                    .await
                    .unwrap();
                *captured.lock().unwrap() = Some((status, serde_json::from_slice(&bytes).unwrap()));
                return StatusCode::BAD_GATEWAY.into_response();
            }
            response
        }
    }))
}

#[tokio::test]
async fn reply_lost_after_commit_then_retry_replays_exact_receipt() {
    let (_dir, store) = temp_store();
    let captured: Captured = Arc::default();
    let app = lose_first_post_reply(store.clone(), captured.clone());
    let server = TestServer::start_router(app).await;
    let req = Req::post(
        commands_path(CONV),
        MAC_TOKEN,
        &body("c-lost", "do the thing"),
    );

    let (status, lost) = send(server.addr, &req).await;
    assert_eq!(status, 502, "client never saw the receipt");
    assert!(lost.get("receipt").is_none());

    // The original attempt demonstrably committed before its reply was lost.
    let (first_status, first) = captured.lock().unwrap().clone().expect("handler ran");
    assert_eq!(first_status, 201);
    assert_eq!(first["replayed"], json!(false));
    assert_eq!(counts(&store), (1, 1, 1));

    let (status, retry) = send(server.addr, &req).await;
    assert_eq!(status, 200);
    assert_eq!(retry["replayed"], json!(true));
    assert_eq!(retry["receipt"], first["receipt"], "exact frozen receipt");
    let (status, query) = send(server.addr, &Req::get("/v1/commands/c-lost", PHONE_TOKEN)).await;
    assert_eq!((status, &query["receipt"]), (200, &first["receipt"]));
    assert_eq!(counts(&store), (1, 1, 1));
    server.stop().await;
}

/// Weaker transport case: the dropped attempt may or may not have committed
/// (hyper may cancel before the handler runs). Only non-duplication is
/// asserted here; the committed-then-lost case is proven above.
#[tokio::test]
async fn dropped_connection_then_same_id_retry_never_duplicates() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let req = Req::post(commands_path(CONV), MAC_TOKEN, &body("c-drop", "x"));
    send_and_drop(server.addr, &req).await;
    let (status, retry) = send(server.addr, &req).await;
    assert!(status == 200 || status == 201);
    let (_, again) = send(server.addr, &req).await;
    assert_eq!(again["receipt"], retry["receipt"]);
    assert_eq!(counts(&store), (1, 1, 1));
    server.stop().await;
}

#[tokio::test]
async fn control_kind_reusing_accepted_id_is_409_not_422() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let path = commands_path(CONV);
    let (status, first) = send(
        server.addr,
        &Req::post(&path, MAC_TOKEN, &body("c-x", "hi")),
    )
    .await;
    assert_eq!(status, 201);

    for kind in ["steer", "interrupt"] {
        let reuse =
            json!({ "command_id": "c-x", "kind": kind, "text": "hi", "expected_run_id": "r1" });
        let (status, err) = send(server.addr, &Req::post(&path, MAC_TOKEN, &reuse)).await;
        assert_eq!(
            (status, err["error"].as_str()),
            (409, Some("command_id_conflict"))
        );
    }
    let fresh =
        json!({ "command_id": "c-new", "kind": "steer", "text": "hi", "expected_run_id": "r1" });
    let (status, err) = send(server.addr, &Req::post(&path, MAC_TOKEN, &fresh)).await;
    assert_eq!(
        (status, err["error"].as_str()),
        (422, Some("unsupported_command"))
    );

    let (_, query) = send(server.addr, &Req::get("/v1/commands/c-x", MAC_TOKEN)).await;
    assert_eq!(query["receipt"], first["receipt"]);
    assert_eq!(counts(&store), (1, 1, 1));
    server.stop().await;
}

#[tokio::test]
async fn identical_retry_from_other_device_keeps_first_origin() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let req_mac = Req::post(commands_path(CONV), MAC_TOKEN, &body("c-dev", "hi"));
    let req_phone = Req::post(commands_path(CONV), PHONE_TOKEN, &body("c-dev", "hi"));
    let (_, first) = send(server.addr, &req_mac).await;
    let (status, replay) = send(server.addr, &req_phone).await;
    assert_eq!(status, 200);
    assert_eq!(replay["receipt"], first["receipt"]);
    assert_eq!(replay["receipt"]["origin_device"], json!("mac"));
    assert_eq!(counts(&store), (1, 1, 1));
    server.stop().await;
}

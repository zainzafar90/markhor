//! HTTP durability: concurrent clients, restart replay, and scoped T45
//! persistence failures (statement abort and real COMMIT failure) returning
//! 503 without acknowledgement, over a real socket and SQLite file.

mod support;

use serde_json::{Value, json};
use support::faults::*;
use support::http::*;
use support::*;
use zenro_intake::Store;

fn body(id: &str, text: &str) -> Value {
    json!({ "command_id": id, "kind": "queue_next", "text": text })
}

#[tokio::test]
async fn concurrent_http_clients_identical_and_distinct() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let addr = server.addr;
    let path = commands_path(CONV);

    let same: Vec<_> = (0..8)
        .map(|_| {
            let path = path.clone();
            tokio::spawn(async move {
                send(addr, &Req::post(path, MAC_TOKEN, &body("c-same", "go"))).await
            })
        })
        .collect();
    let mut results = Vec::new();
    for task in same {
        results.push(task.await.unwrap());
    }
    assert_eq!(results.iter().filter(|r| r.0 == 201).count(), 1);
    assert!(
        results
            .iter()
            .all(|r| r.1["receipt"] == results[0].1["receipt"])
    );

    // Both devices observed revision 1 before racing.
    let race = |id: &'static str, token: &'static str| {
        let p = path.clone();
        let b = json!({ "command_id": id, "kind": "queue_next", "text": "next",
                        "expected_conversation_revision": 1 });
        tokio::spawn(async move { send(addr, &Req::post(p, token, &b)).await })
    };
    let (mac, phone) = (race("c-mac", MAC_TOKEN), race("c-phone", PHONE_TOKEN));
    let (mac, phone) = (mac.await.unwrap(), phone.await.unwrap());
    assert_eq!((mac.0, phone.0), (201, 201));
    let mut positions = [
        mac.1["receipt"]["queue_position"].as_i64(),
        phone.1["receipt"]["queue_position"].as_i64(),
    ];
    positions.sort();
    assert_eq!(positions, [Some(2), Some(3)]);

    let queue_path = format!("/v1/conversations/{CONV}/queue");
    let (_, queue) = send(addr, &Req::get(queue_path, MAC_TOKEN)).await;
    assert_eq!(queue["entries"].as_array().unwrap().len(), 3);
    assert_eq!(counts(&store), (3, 3, 3));
    server.stop().await;
}

#[tokio::test]
async fn receipt_survives_server_restart() {
    let (dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let req = Req::post(commands_path(CONV), MAC_TOKEN, &body("c-1", "durable"));
    let (status, first) = send(server.addr, &req).await;
    assert_eq!(status, 201);
    server.stop().await;
    drop(store);

    let store = Store::open(&dir.path().join("intake.sqlite3"), ENV).unwrap();
    let server = TestServer::start(store.clone()).await;
    let (status, replay) = send(server.addr, &req).await;
    assert_eq!((status, &replay["receipt"]), (200, &first["receipt"]));
    assert_eq!(counts(&store), (1, 1, 1));
    server.stop().await;
}

/// Shared HTTP assertions: 503, no acknowledgement or receipt, nothing
/// persisted, then a same-ID retry after the fault clears is a fresh 201.
async fn assert_unacknowledged_then_fresh(store: &Store, clear: fn(&Store), id: &str) {
    let server = TestServer::start(store.clone()).await;
    let state = durable_state(store);
    let req = Req::post(commands_path(CONV), MAC_TOKEN, &body(id, "will fail"));

    let (status, err) = send(server.addr, &req).await;
    assert_eq!(
        (status, err["error"].as_str()),
        (503, Some("persistence_failed"))
    );
    assert_eq!(err["acknowledged"], json!(false));
    assert!(err.get("receipt").is_none());
    let (status, _) = send(
        server.addr,
        &Req::get(format!("/v1/commands/{id}"), MAC_TOKEN),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(durable_state(store), state);

    clear(store);
    let (status, ok) = send(server.addr, &req).await;
    assert_eq!((status, &ok["replayed"]), (201, &json!(false)));
    server.stop().await;
}

#[tokio::test]
async fn aborted_statement_returns_503_without_acknowledgement() {
    let (_dir, store) = temp_store();
    abort_queue_insert_statement(&store);
    assert_unacknowledged_then_fresh(&store, clear_statement_abort, "c-abort").await;
}

#[tokio::test]
async fn failing_commit_returns_503_without_acknowledgement() {
    let (_dir, store) = temp_store();
    fail_at_commit(&store);
    assert_unacknowledged_then_fresh(&store, clear_commit_failure, "c-commit").await;
}

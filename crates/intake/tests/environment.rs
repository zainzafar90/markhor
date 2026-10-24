//! Environment binding (PROTOCOL §10): a submission that expects another
//! environment is refused before idempotency lookup, so it is neither
//! replayed nor appended. The expectation is transport metadata and never
//! changes the submitted fingerprint.

mod support;

use serde_json::json;
use support::http::*;
use support::*;
use zenro_intake::{IntakeError, Submission};

fn expecting(id: &str, text: &str, environment: &str) -> Submission {
    let mut sub = Submission::queue_next(id, text);
    sub.expected_environment_id = Some(environment.into());
    sub
}

#[test]
fn mismatched_environment_is_refused_without_any_write() {
    let (_dir, store) = temp_store();
    let before = journal(&store);
    assert_eq!(
        store.accept(CONV, "mac", &expecting("cmd-1", "hi", "env-replaced")),
        Err(IntakeError::EnvironmentMismatch { actual: ENV.into() })
    );
    assert_eq!(counts(&store), (0, 0, 0));
    assert_eq!(journal(&store), before);
    assert_eq!(store.conversation_revision(CONV).unwrap(), 0);
}

#[test]
fn accepted_command_is_not_replayed_to_a_mismatched_expectation() {
    let (_dir, store) = temp_store();
    let first = store
        .accept(CONV, "mac", &expecting("cmd-1", "hi", ENV))
        .unwrap();
    assert_eq!(first.environment_id, ENV);
    let mismatched = store.accept(CONV, "mac", &expecting("cmd-1", "hi", "env-replaced"));
    assert!(matches!(
        mismatched,
        Err(IntakeError::EnvironmentMismatch { .. })
    ));
    assert_eq!(counts(&store), (1, 1, 1));
}

#[test]
fn expectation_is_not_part_of_the_intent_fingerprint() {
    let (_dir, store) = temp_store();
    let plain = Submission::queue_next("cmd-1", "same words");
    let bound = expecting("cmd-1", "same words", ENV);
    assert_eq!(plain.fingerprint(CONV), bound.fingerprint(CONV));
    let first = store.accept(CONV, "mac", &plain).unwrap();
    let replay = store.accept(CONV, "mac", &bound).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.receipt, first.receipt, "frozen receipt unchanged");
    assert_eq!(store.queue_view(CONV).unwrap().environment_id, ENV);
    assert_eq!(store.command("cmd-1").unwrap().environment_id, ENV);
}

#[tokio::test]
async fn http_exposes_identity_and_refuses_mismatched_appends() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let mut read = Req::get("/v1/environment", MAC_TOKEN);
    read.origin = Some(ORIGIN);
    let reply = send_full(server.addr, &read).await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.body["environment_id"], json!(ENV));
    assert_eq!(reply.body["journal_generation"], json!(1));
    assert_eq!(reply.header_values("access-control-allow-origin"), [ORIGIN]);

    let body = json!({ "command_id": "c-1", "kind": "queue_next", "text": "hi",
                       "expected_environment_id": "env-replaced" });
    let (status, err) = send(
        server.addr,
        &Req::post(commands_path(CONV), MAC_TOKEN, &body),
    )
    .await;
    assert_eq!(
        (status, err["error"].as_str()),
        (409, Some("environment_mismatch"))
    );
    assert_eq!(err["acknowledged"], json!(false));
    assert_eq!(counts(&store), (0, 0, 0));

    let ok = json!({ "command_id": "c-1", "kind": "queue_next", "text": "hi",
                     "expected_environment_id": ENV });
    let (status, accepted) =
        send(server.addr, &Req::post(commands_path(CONV), MAC_TOKEN, &ok)).await;
    assert_eq!((status, &accepted["environment_id"]), (201, &json!(ENV)));
    server.stop().await;
}

#[tokio::test]
async fn environment_preflight_is_granted_for_the_ui_origin() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store).await;
    let mut req = Req::get("/v1/environment", "");
    req.method = "OPTIONS";
    req.token = None;
    req.origin = Some(ORIGIN);
    req.headers = vec![
        ("Access-Control-Request-Method", "GET"),
        ("Access-Control-Request-Headers", "authorization"),
    ];
    let reply = send_full(server.addr, &req).await;
    assert_eq!(reply.status, 204);
    assert_eq!(reply.header_values("access-control-allow-methods"), ["GET"]);
    server.stop().await;
}

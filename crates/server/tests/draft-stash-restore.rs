#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::draft_stash::{StashList, StashTaken};
use markhor_contract::ids::StashId;
use serde_json::json;
use uuid::Uuid;

use support::server::TestServer;

#[tokio::test]
async fn a_lost_restore_reply_replays_after_restart_only_for_the_winning_request() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = StashId::new_v7();
    let path = format!("/v1/stash/{id}/take");
    let request = json!({ "request_id": Uuid::now_v7() });

    assert_eq!(
        client
            .post(
                "/v1/stash",
                &json!({ "stash_id": id, "text": "keep every byte é" })
            )
            .await
            .status,
        200
    );
    assert_eq!(client.post(&path, &request).await.status, 200);
    server.crash();

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let competing = client
        .post(&path, &json!({ "request_id": Uuid::now_v7() }))
        .await;
    let replay = client.post(&path, &request).await;

    assert_eq!(competing.status, 404);
    assert_eq!(replay.status, 200, "the first reply was never delivered");
    assert_eq!(replay.json::<StashTaken>().text, "keep every byte é");

    let ack = format!("/v1/stash/{id}/ack");

    assert_eq!(
        client
            .post(&ack, &json!({ "request_id": Uuid::now_v7() }))
            .await
            .status,
        404
    );
    assert_eq!(
        client.post(&path, &request).await.json::<StashTaken>().text,
        "keep every byte é"
    );
    assert_eq!(client.post(&ack, &request).await.status, 200);
    assert_eq!(client.post(&ack, &request).await.status, 200);
    assert_eq!(client.post(&path, &request).await.status, 404);
    assert!(
        client
            .get("/v1/stash")
            .await
            .json::<StashList>()
            .entries
            .is_empty()
    );
}

#[tokio::test]
async fn an_unidentified_restore_cannot_destroy_a_draft() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = StashId::new_v7();

    assert_eq!(
        client
            .post("/v1/stash", &json!({ "stash_id": id, "text": "safe" }))
            .await
            .status,
        200
    );
    assert_eq!(
        client
            .post(&format!("/v1/stash/{id}/take"), &json!({}))
            .await
            .status,
        400
    );
    assert_eq!(
        client
            .get("/v1/stash")
            .await
            .json::<StashList>()
            .entries
            .len(),
        1
    );
}

#[tokio::test]
async fn simultaneous_restore_requests_cannot_both_claim_the_same_draft() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = StashId::new_v7();
    let path = format!("/v1/stash/{id}/take");
    let phone = json!({ "request_id": Uuid::now_v7() });
    let laptop = json!({ "request_id": Uuid::now_v7() });

    assert_eq!(
        client
            .post("/v1/stash", &json!({ "stash_id": id, "text": "one owner" }))
            .await
            .status,
        200
    );

    let (first, second) = tokio::join!(client.post(&path, &phone), client.post(&path, &laptop));
    let mut statuses = [first.status, second.status];

    statuses.sort();
    assert_eq!(statuses, [200, 404]);
    assert_eq!(client.post(&path, &phone).await.status, first.status);
    assert_eq!(client.post(&path, &laptop).await.status, second.status);
}

#[tokio::test]
async fn reusing_a_restore_request_for_another_draft_cannot_consume_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let request = json!({ "request_id": Uuid::now_v7() });
    let first = StashId::new_v7();
    let second = StashId::new_v7();

    for id in [first, second] {
        assert_eq!(
            client
                .post("/v1/stash", &json!({ "stash_id": id, "text": "retained" }))
                .await
                .status,
            200
        );
    }

    assert_eq!(
        client
            .post(&format!("/v1/stash/{first}/take"), &request)
            .await
            .status,
        200
    );
    assert_eq!(
        client
            .post(&format!("/v1/stash/{second}/take"), &request)
            .await
            .status,
        400
    );
    assert_eq!(
        client.get("/v1/stash").await.json::<StashList>().entries[0].stash_id,
        second
    );
}

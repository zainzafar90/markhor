#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::draft_stash::StashTaken;
use markhor_contract::ids::StashId;
use markhor_server::SCHEMA_VERSION;
use serde_json::json;
use uuid::Uuid;

use support::recovery::database;
use support::schema_undo_stash_restores::undo_v24;
use support::server::TestServer;

#[tokio::test]
async fn a_v23_server_gains_restore_receipts_and_keeps_its_stashed_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = StashId::new_v7();
    let saved = client
        .post("/v1/stash", &json!({ "stash_id": id, "text": "before" }))
        .await;

    assert_eq!(saved.status, 200);
    server.stop();
    undo_v24(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let request = json!({ "request_id": Uuid::now_v7() });
    let taken = client.post(&format!("/v1/stash/{id}/take"), &request).await;
    let acked = client.post(&format!("/v1/stash/{id}/ack"), &request).await;
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(taken.json::<StashTaken>().text, "before");
    assert_eq!(acked.status, 200);

    server.stop();
}

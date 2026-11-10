#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::draft_stash::StashList;
use markhor_contract::ids::StashId;
use markhor_server::SCHEMA_VERSION;
use serde_json::json;

use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

#[tokio::test]
async fn a_v17_server_gains_an_empty_stash_that_accepts_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());

    server.stop();
    undo_to(&database(dir.path()), 17);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let empty: StashList = client.get("/v1/stash").await.json();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let body = json!({ "stash_id": StashId::new_v7(), "text": "after migration" });

    assert!(empty.entries.is_empty());
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(client.post("/v1/stash", &body).await.status, 200);
}

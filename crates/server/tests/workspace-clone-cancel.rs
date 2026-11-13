#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ProjectId;
use serde_json::json;

use support::server::TestServer;
use support::workspace::error_code;

#[tokio::test]
async fn clone_cancel_is_204_with_nothing_running_and_checks_the_id() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let path = format!("/v1/projects/{}/clone-cancel", ProjectId::new_v7());

    for _ in 0..2 {
        let cancelled = client.post(&path, &json!({})).await;

        assert_eq!(cancelled.status, 204, "{}", cancelled.body);
    }

    let bad = client
        .post("/v1/projects/not-an-id/clone-cancel", &json!({}))
        .await;

    assert_eq!(error_code(&bad), "invalid", "{}", bad.body);
}

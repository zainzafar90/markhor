#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;

#[tokio::test]
async fn favourites_are_per_agent_idempotent_and_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let star = |harness: &str, model: &str, favourite: bool| json!({ "harness": harness, "model": model, "favourite": favourite });

    for body in [
        star("claude", "opus", true),
        star("codex", "gpt-5.5", true),
        star("claude", "opus", true),
        star("claude", "sonnet", true),
        star("claude", "sonnet", false),
    ] {
        assert_eq!(
            client.post("/v1/models/favourites", &body).await.status,
            200
        );
    }

    let bad = client
        .post("/v1/models/favourites", &star("claude", "-rm", true))
        .await;

    assert_eq!(bad.status, 400);
    server.stop();

    let server = TestServer::start(dir.path(), adapter);
    let listed = server.client().get("/v1/models/favourites").await.value();

    assert_eq!(
        listed["favourites"],
        json!([
            { "harness": "claude", "model": "opus" },
            { "harness": "codex", "model": "gpt-5.5" }
        ])
    );
}

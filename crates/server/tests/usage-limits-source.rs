#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::harness::Harness;
use serde_json::Value;

use support::server::TestServer;

#[tokio::test]
async fn limits_say_whether_null_means_not_yet_or_never() {
    let dir = tempfile::tempdir().unwrap();
    let reporting = FakeAdapter::new(Barriers::new());
    let silent = FakeAdapter::new(Barriers::new());

    silent.probes.stop_reporting_limits();

    let server = TestServer::start_harnesses(
        dir.path(),
        vec![(Harness::Claude, reporting), (Harness::Pi, silent)],
    );
    let reply: Value = server.client().get("/v1/usage/limits").await.value();
    let agents = reply["agents"].as_array().unwrap();
    let rows: Vec<(&str, &Value, &str)> = agents
        .iter()
        .map(|agent| {
            (
                agent["harness"].as_str().unwrap(),
                &agent["latest"],
                agent["source"].as_str().unwrap(),
            )
        })
        .collect();

    assert_eq!(
        rows,
        [
            ("claude", &Value::Null, "reported"),
            ("pi", &Value::Null, "unsupported"),
        ]
    );
}

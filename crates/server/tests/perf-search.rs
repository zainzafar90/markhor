#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::search::SearchResults;

use support::flow::{create_conversation, send_new, wait_status};
use support::seed::{p95, seed_history};
use support::server::TestServer;

const SAMPLES: usize = 300;

#[tokio::test]
#[ignore = "perf gate: cargo test -p markhor-server --release --test perf-search -- --ignored --nocapture"]
async fn search_p95_on_50k_messages() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let busy = create_conversation(&server.client()).await;
    let quiet = create_conversation(&server.client()).await;

    server.stop();
    seed_history(&dir.path().join("markhor.sqlite3"), busy);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let needle = send_new(&client, quiet, "needle in the haystack").await;

    wait_status(&client, quiet, needle, CommandStatus::Completed).await;

    let queries = [
        "q=queue".to_owned(),
        "q=ref%20ste%20reas".to_owned(),
        "q=q&limit=50".to_owned(),
        "q=needle".to_owned(),
        "q=nothing%20matches%20this".to_owned(),
        format!("q=queue&conversation_id={quiet}"),
        format!("q=reasoning&conversation_id={busy}&limit=50"),
    ];
    let mut timings = Vec::new();

    for sample in 0..SAMPLES {
        let query = &queries[sample % queries.len()];
        let started = Instant::now();
        let reply = client.get(&format!("/v1/search?{query}")).await;

        timings.push(started.elapsed());
        assert_eq!(reply.status, 200, "{query}: {}", reply.body);
    }

    let common: SearchResults = client.get("/v1/search?q=queue").await.json();
    let p95 = p95(timings);

    println!(
        "PERF 50k messages: search p95 {p95:?} over {SAMPLES} queries, common query {} hits",
        common.hits.len()
    );
    assert_eq!(common.hits.len(), 20);
    assert!(p95 <= Duration::from_millis(300), "p95 {p95:?}");
}

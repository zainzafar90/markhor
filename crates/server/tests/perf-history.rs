#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockPage;
use markhor_contract::command::CommandStatus;

use support::binary::{rss_kib, spawn_markhor};
use support::flow::{create_conversation, send_new, wait_status};
use support::seed::{MESSAGES, p95, seed_history};
use support::server::TestServer;

const SAMPLES: usize = 300;

#[tokio::test]
#[ignore = "perf gate: cargo test -p markhor-server --release --test perf-history -- --ignored --nocapture"]
async fn recent_page_p95_on_50k_messages() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conversation = create_conversation(&server.client()).await;

    server.stop();
    seed_history(&dir.path().join("markhor.sqlite3"), conversation);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let path = format!("/v1/conversations/{conversation}/blocks");
    let mut timings = Vec::new();
    let mut largest = 0;

    for sample in 0..SAMPLES {
        let url = match sample % 3 {
            0 => path.clone(),
            _ => format!("{path}?before={}", 1 + (sample * 997) % MESSAGES),
        };
        let started = Instant::now();
        let reply = client.get(&url).await;

        timings.push(started.elapsed());
        largest = largest.max(reply.body.len());
        assert_eq!(reply.status, 200);
    }

    let recent: BlockPage = client.get(&path).await.json();
    let p95 = p95(timings);

    println!(
        "PERF 50k messages: page p95 {p95:?}, largest page {largest} bytes, first page {} blocks",
        recent.blocks.len()
    );
    assert_eq!(recent.blocks.len(), 100);
    assert_eq!(recent.blocks[0].ordinal, MESSAGES as u64);
    assert!(p95 <= Duration::from_millis(100), "p95 {p95:?}");
    assert!(largest <= 256 * 1024, "largest page {largest}");
}

#[tokio::test]
#[ignore = "perf gate: cargo test -p markhor-server --release --test perf-history -- --ignored --nocapture"]
async fn rss_with_five_idle_conversations() {
    let dir = tempfile::tempdir().unwrap();
    let binary = spawn_markhor(dir.path()).await;
    let client = binary.client.clone();

    for index in 0..5 {
        let conversation = create_conversation(&client).await;
        let command = send_new(&client, conversation, &format!("hello {index}")).await;

        wait_status(&client, conversation, command, CommandStatus::Completed).await;
    }

    tokio::time::sleep(Duration::from_millis(500)).await;

    let rss = rss_kib(binary.child.id().unwrap());

    println!(
        "PERF rss with 5 idle conversations: {} KiB ({:.1} MiB)",
        rss,
        rss as f64 / 1024.0
    );
    assert!(rss <= 250 * 1024, "rss {rss} KiB");
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::{Connection, params};
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::block::BlockPage;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::ConversationId;

use support::binary::{rss_kib, spawn_zenro};
use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

const MESSAGES: usize = 50_000;
const SAMPLES: usize = 300;

/* bulk fixture: 25k user and 25k assistant blocks */
fn seed_history(db: &Path, conversation: ConversationId) {
    let mut conn = Connection::open(db).unwrap();
    let tx = conn.transaction().unwrap();
    let conversation = conversation.to_string();
    let mut seq: i64 = tx
        .query_row("SELECT MAX(seq) FROM journal", [], |row| row.get(0))
        .unwrap();
    let user_text = "Please refactor the queue module and explain each step. ".repeat(4);
    let reply_text = "Here is the change, step by step, with the reasoning behind it. ".repeat(24);

    for turn in 0..MESSAGES / 2 {
        let command = uuid::Uuid::now_v7().to_string();
        let ordinal = (turn * 2 + 1) as i64;

        seq += 1;
        tx.execute(
            "INSERT INTO journal (seq, generation, conversation_id, command_id, type, envelope)
             VALUES (?1, 1, ?2, ?3, 'command.accepted', '{}')",
            params![seq, conversation, command],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO receipts VALUES (?1, ?2, 'queue_next', 'f', ?3, NULL, NULL, ?4, ?5, ?5,
                 '2026-10-24T00:00:00Z', 'fake', 'default', '/tmp')",
            params![command, conversation, user_text, turn as i64 + 1, seq],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO command_states (command_id, conversation_id, queue_position, status)
             VALUES (?1, ?2, ?3, 'completed')",
            params![command, conversation, turn as i64 + 1],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, kind, text)
             VALUES (?1, ?2, ?3, ?4, 'user_text', ?5)",
            params![
                conversation,
                ordinal,
                format!("cmd:{command}"),
                command,
                user_text
            ],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, kind, text)
             VALUES (?1, ?2, ?3, ?4, 'assistant_text', ?5)",
            params![
                conversation,
                ordinal + 1,
                format!("txt:{command}:0"),
                command,
                reply_text
            ],
        )
        .unwrap();
    }

    tx.execute(
        "UPDATE conversations SET next_ordinal = ?2, next_queue_position = ?3 WHERE conversation_id = ?1",
        params![conversation, MESSAGES as i64 + 1, (MESSAGES / 2) as i64 + 1],
    )
    .unwrap();
    tx.commit().unwrap();
}

fn p95(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[(samples.len() * 95).div_ceil(100) - 1]
}

#[tokio::test]
#[ignore = "perf gate: cargo test -p zenro-server --release --test perf-history -- --ignored --nocapture"]
async fn recent_page_p95_on_50k_messages() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conversation = create_conversation(&server.client()).await;

    server.stop();
    seed_history(&dir.path().join("zenro.sqlite3"), conversation);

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
#[ignore = "perf gate: cargo test -p zenro-server --release --test perf-history -- --ignored --nocapture"]
async fn rss_with_five_idle_conversations() {
    let dir = tempfile::tempdir().unwrap();
    let binary = spawn_zenro(dir.path()).await;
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

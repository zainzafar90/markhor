#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::event::RunEndStatus;

use support::recovery::database;
use support::server::TestServer;

const BUDGET: Duration = Duration::from_millis(500);

/* filler blocks, a run end every 1000, then a final one */
fn seed(chats: u32, blocks: u32) -> String {
    format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {chats})
         INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness)
         SELECT printf('01920000-0000-7000-8000-%012d', i), 'chat', '/', 'default', 'n',
             '2026-10-29T00:00:00Z', 'fake' FROM n;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {chats}),
             m(j) AS (SELECT 1 UNION ALL SELECT j + 1 FROM m WHERE j <= {blocks})
         INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text, run_status)
         SELECT printf('01920000-0000-7000-8000-%012d', i), j,
             printf('b-%d-%d', i, j),
             CASE WHEN j = {last} OR j % 1000 = 0 THEN 'run_status' ELSE 'notice' END,
             'filler',
             CASE WHEN j = {last} THEN (CASE WHEN i % 2 = 1 THEN 'failed' ELSE 'completed' END)
                  WHEN j % 1000 = 0 THEN 'interrupted' END
         FROM n, m;",
        last = blocks + 1
    )
}

async fn listed_in(chats: u32, blocks: u32) -> (Duration, Duration, usize, usize) {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    TestServer::start(dir.path(), adapter.clone()).stop();
    database(dir.path())
        .execute_batch(&seed(chats, blocks))
        .unwrap();

    let server = TestServer::start(dir.path(), adapter);
    let baseline_started = Instant::now();
    let baseline = server
        .client()
        .send("GET", "/v1/conversations", &[], None)
        .await;
    let baseline_elapsed = baseline_started.elapsed();
    let baseline: ConversationList = baseline.json();

    assert_eq!(baseline.conversations.len(), chats as usize);
    assert!(
        baseline
            .conversations
            .iter()
            .all(|chat| chat.last_run_outcome.is_none())
    );

    let started = Instant::now();
    let reply = server
        .client()
        .send(
            "GET",
            "/v1/conversations",
            &[(
                "Accept",
                "application/json; markhor-worktrees=1; markhor-summary=1",
            )],
            None,
        )
        .await;
    let elapsed = started.elapsed();
    let list: ConversationList = reply.json();
    let failed = list
        .conversations
        .iter()
        .filter(|chat| {
            chat.last_run_outcome.as_ref().map(|o| o.status) == Some(RunEndStatus::Failed)
        })
        .count();

    println!(
        "listed {} chats in {elapsed:?}, base {baseline_elapsed:?}",
        list.conversations.len()
    );
    (elapsed, baseline_elapsed, list.conversations.len(), failed)
}

#[tokio::test]
async fn ten_thousand_small_chats_list_with_their_outcomes() {
    let (elapsed, baseline, listed, failed) = listed_in(10_000, 20).await;

    assert_eq!(listed, 10_000);
    assert_eq!(failed, 5_000);
    /* outcome lookup must not add history scans */
    assert!(
        elapsed.saturating_sub(baseline) < BUDGET,
        "{elapsed:?}, base {baseline:?}"
    );
}

#[tokio::test]
async fn two_chats_of_fifty_thousand_blocks_list_with_their_outcomes() {
    let (elapsed, _, listed, failed) = listed_in(2, 50_000).await;

    assert_eq!(listed, 2);
    assert_eq!(failed, 1);
    assert!(elapsed < BUDGET, "{elapsed:?}");
}

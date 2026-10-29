#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Instant;

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::block::ConversationList;
use zenro_contract::event::RunEndStatus;

use support::recovery::database;
use support::server::TestServer;

const CHATS: u32 = 10_000;
const BLOCKS_PER_CHAT: u32 = 20;

/* every chat: filler blocks, then an end; odd chats failed */
fn seed() -> String {
    format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {CHATS})
         INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness)
         SELECT printf('01920000-0000-7000-8000-%012d', i), 'chat', '/', 'default', 'n',
             '2026-10-29T00:00:00Z', 'fake' FROM n;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {CHATS}),
             m(j) AS (SELECT 1 UNION ALL SELECT j + 1 FROM m WHERE j <= {BLOCKS_PER_CHAT})
         INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text, run_status)
         SELECT printf('01920000-0000-7000-8000-%012d', i), j,
             printf('b-%d-%d', i, j),
             CASE WHEN j = {last} THEN 'run_status' ELSE 'notice' END,
             'filler',
             CASE WHEN j = {last} THEN (CASE WHEN i % 2 = 1 THEN 'failed' ELSE 'completed' END) END
         FROM n, m;",
        last = BLOCKS_PER_CHAT + 1
    )
}

#[tokio::test]
async fn ten_thousand_chats_list_with_their_outcomes_in_one_pass() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    TestServer::start(dir.path(), adapter.clone()).stop();
    database(dir.path()).execute_batch(&seed()).unwrap();

    let server = TestServer::start(dir.path(), adapter);
    let started = Instant::now();
    let reply = server
        .client()
        .send(
            "GET",
            "/v1/conversations",
            &[("Accept", "application/json; zenro-summary=1")],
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

    println!("listed {} chats in {elapsed:?}", list.conversations.len());
    assert_eq!(list.conversations.len(), CHATS as usize);
    assert_eq!(failed, CHATS as usize / 2);
    assert!(elapsed.as_secs() < 5, "{elapsed:?}");
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

#[path = "../examples/seed-history/seed-rows.rs"]
mod seed_rows;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::CommandId;
use rusqlite::Connection;

use support::flow::create_conversation;
use support::rewind::{rewind, shown};
use support::server::TestServer;

#[tokio::test]
async fn a_rewindable_seed_folds_at_a_turn_past_the_first() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("markhor.sqlite3");
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let chat = create_conversation(&server.client()).await;

    server.stop();
    seed_rows::seed_conversation(&db, &chat.to_string(), 8, true, seed_rows::ReplySize::Real)
        .unwrap();

    let block: String = Connection::open(&db)
        .unwrap()
        .query_row(
            "SELECT block_id FROM blocks WHERE kind = 'user_text' ORDER BY ordinal LIMIT 1 OFFSET 2",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let expected = shown(&client, chat).await;
    let reply = rewind(&client, chat, CommandId::new_v7(), &block, expected, None).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["state"]["turns"], 2);
    server.stop();
}

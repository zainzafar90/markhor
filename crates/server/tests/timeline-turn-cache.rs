#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use support::bookmark::{block_id, bookmark, chat_with_turns, turns};
use support::client::Client;
use support::flow::{send_new, wait_status};
use support::recovery::database;
use support::rewind::{rewind, shown, undo};
use support::server::TestServer;

const TRUTH_SQL: &str = "SELECT b.ordinal, EXISTS (SELECT 1 FROM message_bookmarks m
        WHERE m.conversation_id = b.conversation_id AND m.block_id = b.block_id)
    FROM blocks b WHERE b.conversation_id = ?1 AND b.kind = 'user_text' AND b.rewind_id IS NULL
    ORDER BY b.ordinal";

type Turns = Vec<(u64, bool)>;

/* what the database says, read without the server */
fn truth(dir: &Path, chat: ConversationId) -> Turns {
    let conn = database(dir);
    let mut statement = conn.prepare(TRUTH_SQL).unwrap();

    statement
        .query_map([chat.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/* one slot per turn while a chat has at most 400 */
async fn served(client: &Client, chat: ConversationId) -> Turns {
    let reply = turns(client, chat, 400).await;

    reply
        .groups
        .iter()
        .map(|group| (group.ordinal, group.bookmarked))
        .collect()
}

fn start(dir: &Path) -> TestServer {
    TestServer::start(dir, FakeAdapter::new(Barriers::new()))
}

async fn say(client: &Client, chat: ConversationId, text: &str) {
    let command = send_new(client, chat, text).await;

    wait_status(client, chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn a_repeat_read_comes_from_memory() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 2).await;
    let first = served(&client, chat).await;

    /* this connection has no watcher, so only a cached read misses it */
    database(dir.path())
        .execute(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text)
             VALUES (?1, 900, 'sneaked', 'user_text', 'x')",
            [chat.to_string()],
        )
        .unwrap();

    assert_eq!(first.len(), 2);
    assert_eq!(served(&client, chat).await, first);
    server.stop();
}

#[tokio::test]
async fn a_new_user_turn_shows_in_the_next_read() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 2).await;

    assert_eq!(served(&client, chat).await.len(), 2);
    say(&client, chat, "third").await;

    let now = served(&client, chat).await;

    assert_eq!(now.len(), 3);
    assert_eq!(now, truth(dir.path(), chat));
    server.stop();
}

#[tokio::test]
async fn a_bookmark_shows_and_clears_in_the_next_read() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let target = block_id(commands[1]);

    assert!(served(&client, chat).await.iter().all(|turn| !turn.1));
    bookmark(&client, chat, &target, true).await;

    let marked = served(&client, chat).await;

    assert_eq!(marked.iter().filter(|turn| turn.1).count(), 1);
    assert_eq!(marked, truth(dir.path(), chat));

    bookmark(&client, chat, &target, false).await;
    assert!(served(&client, chat).await.iter().all(|turn| !turn.1));
    server.stop();
}

#[tokio::test]
async fn a_rewind_hides_turns_and_undo_brings_them_back_with_their_bookmarks() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 4).await;

    bookmark(&client, chat, &block_id(commands[2]), true).await;

    let before = served(&client, chat).await;
    let expected = shown(&client, chat).await;
    let rewind_id = CommandId::new_v7();
    let cut = rewind(
        &client,
        chat,
        rewind_id,
        &block_id(commands[2]),
        expected,
        None,
    )
    .await;

    assert_eq!(cut.status, 200, "{}", cut.body);

    let hidden = served(&client, chat).await;

    assert_eq!(hidden.len(), 2);
    assert_eq!(hidden, truth(dir.path(), chat));

    assert_eq!(
        undo(&client, chat, &rewind_id.to_string()).await.status,
        200
    );
    assert_eq!(served(&client, chat).await, before);
    assert_eq!(before, truth(dir.path(), chat));
    server.stop();
}

#[tokio::test]
async fn archiving_a_chat_keeps_its_turns_right() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;

    assert_eq!(served(&client, chat).await.len(), 2);

    let path = format!("/v1/conversations/{chat}/archive");

    assert_eq!(client.post(&path, &json!({})).await.status, 200);
    bookmark(&client, chat, &block_id(commands[0]), true).await;

    let now = served(&client, chat).await;

    assert_eq!(now, truth(dir.path(), chat));
    assert!(now[0].1);
    server.stop();
}

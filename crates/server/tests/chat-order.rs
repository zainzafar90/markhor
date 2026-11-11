#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{create_conversation, journal, of_type};
use support::recovery::database;
use support::server::TestServer;

async fn order(client: &Client) -> Vec<(ConversationId, Option<u64>)> {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .into_iter()
        .map(|chat| (chat.conversation_id, chat.marks.order))
        .collect()
}

fn ranked(rows: &[(ConversationId, Option<u64>)], id: ConversationId) -> Option<u64> {
    rows.iter().find(|(chat, _)| *chat == id).unwrap().1
}

async fn move_chat(client: &Client, id: ConversationId, body: Value) -> (u16, Value) {
    let reply = client
        .post(&format!("/v1/conversations/{id}/marks"), &body)
        .await;

    (reply.status, reply.value())
}

fn body(target: ConversationId, place: &str) -> Value {
    json!({ "mark": "move", "target": target, "place": place })
}

async fn shown(client: &Client) -> Vec<ConversationId> {
    let mut rows = order(client).await;

    rows.sort_by_key(|(_, rank)| rank.unwrap_or(u64::MAX));
    rows.into_iter().map(|(id, _)| id).collect()
}

#[tokio::test]
async fn a_move_ranks_the_run_then_one_row_and_journals_each_change() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let a = create_conversation(&client).await;
    let b = create_conversation(&client).await;
    let c = create_conversation(&client).await;

    assert!(order(&client).await.iter().all(|(_, rank)| rank.is_none()));

    let (status, _) = move_chat(&client, c, body(a, "before")).await;
    let rows = order(&client).await;

    assert_eq!(status, 200);
    assert!(ranked(&rows, b) < ranked(&rows, c));
    assert!(ranked(&rows, c) < ranked(&rows, a));

    let events = journal(&client).await;

    assert_eq!(of_type(&events, "conversation.marked").len(), 3);

    let (_, again) = move_chat(&client, c, body(b, "after")).await;
    let before_gap = journal(&client).await.len();
    let (_, second) = move_chat(&client, a, body(b, "after")).await;
    let rows = order(&client).await;

    assert_eq!(again["replayed"], true);
    assert_eq!(second["replayed"], false);
    assert_eq!(journal(&client).await.len(), before_gap + 1);
    assert!(ranked(&rows, b) < ranked(&rows, a) && ranked(&rows, a) < ranked(&rows, c));
    assert!(matches!(
        of_type(&journal(&client).await, "conversation.marked")
            .last()
            .unwrap()
            .event,
        Event::ConversationMarked(_)
    ));
}

#[tokio::test]
async fn bad_moves_are_refused_and_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let a = create_conversation(&client).await;
    let b = create_conversation(&client).await;
    let stranger = ConversationId::new_v7();
    let bad = [
        (a, body(a, "before")),
        (a, body(b, "sideways")),
        (
            a,
            json!({ "mark": "move", "target": b, "place": "before", "run": [a, b] }),
        ),
    ];

    for (id, request) in bad {
        assert_eq!(
            move_chat(&client, id, request.clone()).await.0,
            400,
            "{request}"
        );
    }

    assert_eq!(move_chat(&client, a, body(stranger, "before")).await.0, 404);
    assert_eq!(move_chat(&client, stranger, body(b, "before")).await.0, 404);
    assert!(order(&client).await.iter().all(|(_, rank)| rank.is_none()));
    server.stop();
}

#[tokio::test]
async fn chats_of_two_projects_cannot_be_ordered_together() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let a = create_conversation(&server.client()).await;
    let b = create_conversation(&server.client()).await;

    server.stop();
    database(dir.path())
        .execute_batch(&format!(
            "PRAGMA foreign_keys = OFF;
             UPDATE conversations SET project_id = '01a1c91b-22e5-73d0-b035-072b11f4e920' WHERE conversation_id = '{b}'"
        ))
        .unwrap();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    assert_eq!(move_chat(&client, a, body(b, "before")).await.0, 400);
    assert!(order(&client).await.iter().all(|(_, rank)| rank.is_none()));
}

fn clone_chats(dir: &std::path::Path, seed: ConversationId, count: usize) {
    let db = database(dir);
    let mut columns = db.prepare("PRAGMA table_info(conversations)").unwrap();
    let names: Vec<String> = columns
        .query_map([], |row| row.get(1))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let rest = names[1..].join(", ");

    db.execute_batch("PRAGMA foreign_keys = OFF").unwrap();

    for _ in 0..count {
        db.execute(
            &format!(
                "INSERT INTO conversations (conversation_id, {rest})
                 SELECT ?1, {rest} FROM conversations WHERE conversation_id = ?2"
            ),
            [ConversationId::new_v7().to_string(), seed.to_string()],
        )
        .unwrap();
    }
}

#[tokio::test]
async fn a_stale_device_cannot_undo_a_finished_move() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let mut ids = Vec::new();

    for _ in 0..4 {
        ids.push(create_conversation(&client).await);
    }

    let [a, b, c, d] = [ids[0], ids[1], ids[2], ids[3]];

    move_chat(&client, a, body(b, "before")).await;
    move_chat(&client, d, body(c, "after")).await;

    let start = shown(&client).await;

    /* stale device moves C before B */
    assert_eq!(move_chat(&client, d, body(b, "before")).await.0, 200);
    assert_eq!(move_chat(&client, c, body(b, "before")).await.0, 200);

    let end = shown(&client).await;
    let at = |id| end.iter().position(|chat| *chat == id).unwrap();

    assert_eq!(start.len(), 4);
    assert!(at(d) < at(c) && at(c) < at(b), "{end:?}");
}

#[tokio::test]
async fn a_move_in_a_run_over_five_hundred_chats_works() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let first = create_conversation(&client).await;
    let last = create_conversation(&client).await;

    server.stop();
    clone_chats(dir.path(), first, 598);
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    assert_eq!(move_chat(&client, last, body(first, "before")).await.0, 200);

    let end = shown(&client).await;
    let at = |id| end.iter().position(|chat| *chat == id).unwrap();

    assert_eq!(end.len(), 600);
    assert!(at(last) < at(first));
}

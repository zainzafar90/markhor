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

fn body(target: ConversationId, place: &str, run: &[ConversationId]) -> Value {
    json!({ "mark": "move", "target": target, "place": place, "run": run })
}

#[tokio::test]
async fn a_move_ranks_the_run_then_one_row_and_journals_each_change() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let a = create_conversation(&client).await;
    let b = create_conversation(&client).await;
    let c = create_conversation(&client).await;
    let run = [a, b, c];

    assert!(order(&client).await.iter().all(|(_, rank)| rank.is_none()));

    let (status, _) = move_chat(&client, c, body(a, "before", &run)).await;
    let rows = order(&client).await;

    assert_eq!(status, 200);
    assert!(ranked(&rows, c) < ranked(&rows, a));
    assert!(ranked(&rows, a) < ranked(&rows, b));

    let events = journal(&client).await;

    assert_eq!(of_type(&events, "conversation.marked").len(), 3);

    let (_, again) = move_chat(&client, b, body(a, "after", &[c, a, b])).await;
    let before_gap = journal(&client).await.len();
    let (_, second) = move_chat(&client, a, body(b, "after", &[c, a, b])).await;
    let rows = order(&client).await;

    assert_eq!(again["replayed"], true);
    assert_eq!(second["replayed"], false);
    assert_eq!(journal(&client).await.len(), before_gap + 1);
    assert!(ranked(&rows, c) < ranked(&rows, b) && ranked(&rows, b) < ranked(&rows, a));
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
    let too_many = vec![a; 501];
    let bad = [
        (a, body(a, "before", &[a, b])),
        (a, body(b, "before", &[a])),
        (a, body(b, "before", &[b])),
        (a, body(b, "before", &[a, b, b])),
        (a, body(b, "sideways", &[a, b])),
        (a, body(b, "before", &too_many)),
    ];

    for (id, request) in bad {
        assert_eq!(
            move_chat(&client, id, request.clone()).await.0,
            400,
            "{request}"
        );
    }

    assert_eq!(
        move_chat(&client, a, body(b, "before", &[a, b, stranger]))
            .await
            .0,
        404
    );
    assert_eq!(
        move_chat(&client, stranger, body(b, "before", &[stranger, b]))
            .await
            .0,
        404
    );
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

    assert_eq!(
        move_chat(&client, a, body(b, "before", &[a, b])).await.0,
        400
    );
    assert!(order(&client).await.iter().all(|(_, rank)| rank.is_none()));
}

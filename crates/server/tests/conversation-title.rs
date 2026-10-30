#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::event::{Event, TitleSource};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::{Client, HttpReply};
use support::flow::{create_conversation, journal, send_new};
use support::server::TestServer;

async fn title_of(client: &Client, id: ConversationId) -> String {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .into_iter()
        .find(|summary| summary.conversation_id == id)
        .map(|summary| summary.title)
        .unwrap()
}

async fn rename(client: &Client, id: ConversationId, title: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{id}/title"),
            &json!({ "title": title }),
        )
        .await
}

async fn titled(client: &Client, id: ConversationId) -> Vec<(String, TitleSource)> {
    journal(client)
        .await
        .into_iter()
        .filter(|event| event.conversation_id == Some(id))
        .filter_map(|event| match event.event {
            Event::ConversationTitled { title, source } => Some((title, source)),
            _ => None,
        })
        .collect()
}

fn server() -> (tempfile::TempDir, TestServer) {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    (dir, server)
}

#[tokio::test]
async fn the_first_message_titles_the_chat_once() {
    let (_dir, server) = server();
    let client = server.client();
    let id = create_conversation(&client).await;

    assert_eq!(title_of(&client, id).await, "New chat");

    send_new(
        &client,
        id,
        "\n   Fix   the flaky\tlogin test  \nwith details",
    )
    .await;
    send_new(&client, id, "Something else entirely").await;

    assert_eq!(title_of(&client, id).await, "Fix the flaky login test");
    assert_eq!(
        titled(&client, id).await,
        vec![("Fix the flaky login test".to_owned(), TitleSource::Auto)]
    );
    assert_eq!(rename(&client, id, "Login work").await.status, 200);
    assert_eq!(title_of(&client, id).await, "Login work");
}

#[tokio::test]
async fn a_rename_is_never_overwritten_and_repeats_are_idempotent() {
    let (_dir, server) = server();
    let client = server.client();
    let renamed = create_conversation(&client).await;
    let reply = rename(&client, renamed, "  Zebra plan  ").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["title"], "Zebra plan");
    assert_eq!(reply.value()["replayed"], false);

    send_new(&client, renamed, "first message").await;

    let again = rename(&client, renamed, "Zebra plan").await;

    assert_eq!(again.status, 200);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(title_of(&client, renamed).await, "Zebra plan");
    assert_eq!(
        titled(&client, renamed).await,
        vec![("Zebra plan".to_owned(), TitleSource::User)]
    );

    let search = client.get("/v1/search?q=Zebra").await.value();

    assert_eq!(search["hits"], json!([]), "search must ignore titles");

    let kept_default = create_conversation(&client).await;

    assert_eq!(rename(&client, kept_default, "New chat").await.status, 200);
    send_new(&client, kept_default, "would be an auto title").await;
    assert_eq!(title_of(&client, kept_default).await, "New chat");
}

#[tokio::test]
async fn a_created_title_is_not_replaced() {
    let (_dir, server) = server();
    let client = server.client();
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "title": "Plan" });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);
    send_new(&client, id, "first message").await;
    assert_eq!(title_of(&client, id).await, "Plan");
    assert!(titled(&client, id).await.is_empty());
}

#[tokio::test]
async fn a_rename_racing_the_first_message_always_wins() {
    let (_dir, server) = server();
    let client = server.client();

    for round in 0..8 {
        let id = create_conversation(&client).await;
        let title = format!("Mine {round}");
        let (renamed, _) = tokio::join!(
            rename(&client, id, &title),
            send_new(&client, id, "auto title candidate")
        );

        assert_eq!(renamed.status, 200, "{}", renamed.body);
        assert_eq!(title_of(&client, id).await, title);

        let events = titled(&client, id).await;

        assert_eq!(events.last(), Some(&(title, TitleSource::User)));
        assert!(events.len() <= 2, "{events:?}");
    }
}

#[tokio::test]
async fn rename_rejects_invalid_titles_and_stores_nothing() {
    let (_dir, server) = server();
    let client = server.client();
    let id = create_conversation(&client).await;
    let path = format!("/v1/conversations/{id}/title");
    let too_long = "x".repeat(121);
    let bodies: [Value; 6] = [
        json!({ "title": "" }),
        json!({ "title": "   " }),
        json!({ "title": too_long }),
        json!({ "title": "bell\u{7}" }),
        json!({ "title": "ok", "source": "user" }),
        json!({}),
    ];

    for body in &bodies {
        let reply = client.post(&path, body).await;

        assert_eq!(reply.status, 400, "{body} gave {}", reply.body);
        assert_eq!(reply.value()["error"], "invalid");
    }

    let missing = rename(&client, ConversationId::new_v7(), "Fine").await;

    assert_eq!(missing.status, 404);
    assert_eq!(missing.value()["error"], "not_found");
    assert_eq!(
        client
            .post(
                "/v1/conversations/not-a-uuid/title",
                &json!({ "title": "x" })
            )
            .await
            .status,
        400
    );
    assert!(titled(&client, id).await.is_empty());

    let longest = "y".repeat(120);

    assert_eq!(rename(&client, id, &longest).await.status, 200);
    assert_eq!(title_of(&client, id).await, longest);
}

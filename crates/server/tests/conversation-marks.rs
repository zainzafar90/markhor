#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::{ConversationList, ConversationSummary};
use markhor_contract::command::CommandStatus;
use markhor_contract::conversation_marks::{MarksReply, Snooze};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{create_conversation, head, journal, of_type, send_new, wait_status};
use support::server::TestServer;

async fn summary(client: &Client, id: ConversationId) -> ConversationSummary {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .into_iter()
        .find(|item| item.conversation_id == id)
        .unwrap()
}

async fn mark(client: &Client, id: ConversationId, body: Value) -> (u16, Value) {
    let reply = client
        .post(&format!("/v1/conversations/{id}/marks"), &body)
        .await;

    (reply.status, reply.value())
}

async fn finished_chat(client: &Client) -> ConversationId {
    let id = create_conversation(client).await;
    let command = send_new(client, id, "hello").await;

    wait_status(client, id, command, CommandStatus::Completed).await;

    id
}

#[tokio::test]
async fn seen_is_shared_journaled_once_and_never_reorders_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = finished_chat(&client).await;
    let before = summary(&client, id).await;

    assert!(
        before.output_seq > before.marks.seen_seq,
        "finished means unread"
    );

    let body = json!({ "mark": "seen", "seq": before.output_seq });
    let (status, first) = mark(&client, id, body.clone()).await;
    let (_, again) = mark(&client, id, body).await;
    let after = summary(&client, id).await;

    assert_eq!(status, 200, "{first}");
    assert_eq!(
        (first["replayed"].clone(), again["replayed"].clone()),
        (json!(false), json!(true))
    );
    assert_eq!(after.marks.seen_seq, before.output_seq);
    assert_eq!(after.last_activity_at, before.last_activity_at);

    let events = journal(&client).await;
    let marked = of_type(&events, "conversation.marked");

    assert_eq!(marked.len(), 1);
    assert!(matches!(&marked[0].event, Event::ConversationMarked(marks) if *marks == after.marks));
}

#[tokio::test]
async fn pin_and_snooze_wait_for_newer_output_and_bad_input_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = finished_chat(&client).await;
    let output_seq = summary(&client, id).await.output_seq;

    assert_eq!(
        mark(&client, id, json!({ "mark": "pin", "pinned": true }))
            .await
            .0,
        200
    );

    let until = json!({ "mark": "snooze", "until": "2999-01-02T09:00:00+02:00" });
    let (status, reply) = mark(&client, id, until).await;
    let reply: MarksReply = serde_json::from_value(reply).unwrap();

    assert_eq!(status, 200);
    assert!(reply.marks.pinned);
    assert_eq!(
        reply.marks.snooze,
        Some(Snooze {
            after_seq: output_seq,
            until: Some("2999-01-02T07:00:00.000Z".to_owned())
        })
    );

    let past_head = json!({ "mark": "seen", "seq": head(&client).await + 1 });
    let rejected = [
        past_head,
        json!({ "mark": "snooze", "until": "tomorrow" }),
        json!({ "mark": "snooze", "until": "2001-01-01T00:00:00Z" }),
        json!({ "mark": "unread" }),
    ];

    for body in rejected {
        assert_eq!(mark(&client, id, body.clone()).await.0, 400, "{body}");
    }

    let unknown = ConversationId::new_v7();

    assert_eq!(
        mark(&client, unknown, json!({ "mark": "wake" })).await.0,
        404
    );
    assert_eq!(summary(&client, id).await.marks, reply.marks);
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{AttachmentId, CommandId, ConversationId, TransferId};
use serde_json::{Value, json};

use support::attachment::new_body;
use support::bookmark::block_id;
use support::client::Client;
use support::flow::{create_conversation, queue_next, send_new, wait_status};
use support::handoff::{pick, start};
use support::hub::hub_client;
use support::rewind::{rewind, shown};

/* a chat with a failed turn, so its queue is paused with two messages waiting */
async fn paused_chat(
    client: &Client,
    claude: &markhor_adapter_fake::FakeAdapter,
) -> (ConversationId, CommandId, [CommandId; 2]) {
    let chat = create_conversation(client).await;

    claude.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let failed = send_new(client, chat, "fails").await;

    wait_status(client, chat, failed, CommandStatus::Failed).await;

    let one = CommandId::new_v7();
    let two = CommandId::new_v7();

    for (id, text) in [(one, "first queued"), (two, "second queued")] {
        let queued = client
            .post(
                &format!("/v1/conversations/{chat}/commands"),
                &queue_next(id, text),
            )
            .await;

        assert_eq!(queued.status, 201, "{}", queued.body);
    }

    (chat, failed, [one, two])
}

async fn lock(client: &Client, chat: ConversationId) -> TransferId {
    let id = TransferId::new_v7();

    let locked = client
        .post(
            &format!("/v1/transfers/{id}/source/{chat}/lock"),
            &json!({ "target_name": "mac" }),
        )
        .await;

    assert_eq!(locked.status, 200, "{}", locked.body);

    id
}

async fn post(client: &Client, path: String, body: Value) -> (String, u16, String) {
    let reply = client.post(&path, &body).await;

    (path, reply.status, reply.body)
}

#[tokio::test]
async fn every_change_to_a_chat_that_is_leaving_is_refused_until_it_is_unlocked() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = hub_client(&server, "hub");
    let (chat, failed, [one, two]) = paused_chat(&client, &agents.claude).await;
    let last = shown(&client, chat).await;

    let transfer = lock(&client, chat).await;

    let c = format!("/v1/conversations/{chat}");
    let upload = new_body(AttachmentId::new_v7(), "a.txt", "file", "text/plain", 1);

    let mut replies = vec![
        post(
            &client,
            format!("{c}/settings"),
            json!({ "default_model": "sonnet" }),
        )
        .await,
        post(&client, format!("{c}/title"), json!({ "title": "renamed" })).await,
        post(
            &client,
            format!("{c}/marks"),
            json!({ "mark": "pin", "pinned": true }),
        )
        .await,
        post(
            &client,
            format!("{c}/bookmarks"),
            json!({ "block_id": block_id(failed), "bookmarked": true }),
        )
        .await,
        post(&client, format!("{c}/queue/resume"), json!({})).await,
        post(
            &client,
            format!("/v1/commands/{one}/edit"),
            json!({ "text": "changed" }),
        )
        .await,
        post(
            &client,
            format!("/v1/commands/{two}/move"),
            json!({ "before": one }),
        )
        .await,
        post(
            &client,
            format!("/v1/commands/{two}/resolve"),
            json!({ "action": "cancel" }),
        )
        .await,
        post(&client, format!("{c}/archive"), json!({})).await,
        post(&client, format!("{c}/unarchive"), json!({})).await,
        post(&client, format!("{c}/attachments"), upload).await,
    ];

    let switch = pick(&client, chat, "codex").await;

    let rewound = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(failed),
        last,
        None,
    )
    .await;

    replies.push(("agent".to_owned(), switch.status, switch.body));
    replies.push(("rewind".to_owned(), rewound.status, rewound.body));

    let allowed: Vec<_> = replies
        .iter()
        .filter(|(_, status, body)| *status != 409 || !body.contains("chat_moving"))
        .collect();

    assert!(allowed.is_empty(), "not refused: {allowed:#?}");

    let seen = post(
        &client,
        format!("{c}/marks"),
        json!({ "mark": "seen", "seq": 1 }),
    )
    .await;

    assert_eq!(seen.1, 200, "reading stays allowed: {}", seen.2);

    let unlocked = client
        .post(
            &format!("/v1/transfers/{transfer}/source/{chat}/unlock"),
            &json!({}),
        )
        .await;

    assert_eq!(unlocked.status, 200, "{}", unlocked.body);

    let renamed = post(&client, format!("{c}/title"), json!({ "title": "after" })).await;

    assert_eq!(renamed.1, 200, "unlocked again: {}", renamed.2);
}

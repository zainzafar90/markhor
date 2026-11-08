#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::chat_find::ChatFindResults;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;

use support::client::Client;
use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

async fn find(client: &Client, conversation: ConversationId, q: &str) -> ChatFindResults {
    let reply = client
        .get(&format!(
            "/v1/conversations/{conversation}/find?q={}",
            encode(q)
        ))
        .await;

    assert_eq!(reply.status, 200, "{q}: {}", reply.body);

    reply.json()
}

async fn finished(client: &Client, conversation: ConversationId, text: &str) {
    let command = send_new(client, conversation, text).await;

    wait_status(client, conversation, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn replies_count_what_is_shown_not_link_targets_or_fence_languages() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    finished(
        &client,
        chat,
        "[the guide](https://flaky.example/guide) and [café](https://café.example)\n```flaky\nx\n```",
    )
    .await;

    /* plain prompt; rendered echo */
    assert_eq!(find(&client, chat, "guide").await.counts, [2, 1]);
    assert_eq!(find(&client, chat, "café").await.counts, [2, 1]);
    assert_eq!(find(&client, chat, "flaky").await.counts, [2]);
    assert_eq!(find(&client, chat, "example").await.counts, [2]);
}

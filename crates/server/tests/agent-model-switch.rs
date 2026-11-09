#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;

use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn a_model_the_agent_switches_to_mid_run_becomes_the_chats_model() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().model_changed("deep").completed());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "hi").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let shown = list
        .conversations
        .iter()
        .find(|summary| summary.conversation_id == chat)
        .unwrap();

    assert_eq!(shown.default_model, "deep");
}

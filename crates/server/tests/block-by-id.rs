#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::{Block, BlockKind, user_block_id};
use markhor_contract::command::CommandStatus;
use support::flow::{create_conversation, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn a_block_is_read_by_id_for_its_own_chat_only() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("working").hang());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let other = create_conversation(&client).await;
    let command = send_new(&client, conversation, "long task").await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;

    let active = page(&client, conversation).await.active_run.unwrap();

    assert_eq!(active.command_id, Some(command));

    let id = user_block_id(command);
    let found = client
        .get(&format!("/v1/conversations/{conversation}/blocks/{}", id.0))
        .await;

    assert_eq!(found.status, 200, "{}", found.body);

    let block: Block = found.json();

    assert_eq!(block.block_id, id);
    assert!(matches!(block.kind, BlockKind::UserText { ref text, .. } if text == "long task"));

    let missing = client
        .get(&format!("/v1/conversations/{conversation}/blocks/cmd:nope"))
        .await;
    let foreign = client
        .get(&format!("/v1/conversations/{other}/blocks/{}", id.0))
        .await;

    assert_eq!(missing.status, 404, "{}", missing.body);
    assert_eq!(foreign.status, 404, "{}", foreign.body);
}

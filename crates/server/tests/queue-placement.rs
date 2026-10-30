#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::flow::{create_conversation, page, send, wait_status};
use support::server::TestServer;

fn label(block: &Block) -> String {
    match &block.kind {
        BlockKind::UserText { text, .. } => format!("user:{text}"),
        BlockKind::AssistantText { text } => format!("reply:{text}"),
        BlockKind::Tool { tool_id, .. } => format!("tool:{tool_id}"),
        BlockKind::RunStatus { .. } => "end".to_owned(),
        BlockKind::Reasoning { .. } => "reasoning".to_owned(),
        BlockKind::Approval { tool_name, .. } => format!("approval:{tool_name}"),
        BlockKind::Question { .. } => "question".to_owned(),
        BlockKind::Compaction { .. } => "compaction".to_owned(),
        BlockKind::Notice { text } => format!("notice:{text}"),
        BlockKind::ForkSeam { .. } => "seam".to_owned(),
        BlockKind::AgentSwitch { .. } => "switch".to_owned(),
    }
}

fn in_order(mut blocks: Vec<Block>) -> Vec<String> {
    blocks.sort_by_key(|block| block.ordinal);
    blocks.iter().map(label).collect()
}

#[tokio::test]
async fn a_queued_message_takes_its_place_when_it_runs() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().delay_ms(100).text("a").completed());
    adapter.push_script(Script::new().session().text("b").completed());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let (one, two) = (CommandId::new_v7(), CommandId::new_v7());

    assert_eq!(send(&client, conversation, one, "first").await.status, 201);
    assert_eq!(send(&client, conversation, two, "second").await.status, 201);

    wait_status(&client, conversation, two, CommandStatus::Completed).await;

    let blocks = page(&client, conversation).await.blocks;

    assert_eq!(
        in_order(blocks),
        [
            "user:first",
            "reply:a",
            "end",
            "user:second",
            "reply:b",
            "end"
        ]
    );
}

#[tokio::test]
async fn the_newest_page_keeps_queued_messages_past_its_window() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let mut busy = Script::new().session().delay_ms(500);

    for index in 0..120 {
        let tool = format!("t{index}");

        busy = busy.tool_call(&tool, "Read", "{}");
    }

    adapter.push_script(busy.hang());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let (one, two) = (CommandId::new_v7(), CommandId::new_v7());

    assert_eq!(send(&client, conversation, one, "busy").await.status, 201);

    wait_status(&client, conversation, one, CommandStatus::Running).await;
    assert_eq!(
        send(&client, conversation, two, "waiting").await.status,
        201
    );

    let mut labels = Vec::new();

    for _ in 0..50 {
        labels = page(&client, conversation)
            .await
            .blocks
            .iter()
            .map(label)
            .collect();

        if labels
            .iter()
            .filter(|label| label.starts_with("tool:"))
            .count()
            >= 100
        {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    assert!(labels.contains(&"user:waiting".to_owned()), "{labels:?}");
}

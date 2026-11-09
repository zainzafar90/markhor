#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;

use support::flow::{create_conversation, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn a_recovered_run_closes_the_tool_rows_it_left_open() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Bash", "{\"command\":\"sleep 9\"}")
            .hang(),
    );

    let command = send_new(&client, chat, "run it").await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    wait_status(&client, chat, command, CommandStatus::DispatchUnknown).await;

    let tools: Vec<_> = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::Tool {
                is_error,
                output_preview,
                ..
            } => Some((is_error, output_preview)),
            _ => None,
        })
        .collect();

    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].0, Some(true));
    assert!(tools[0].1.as_deref().is_some_and(|text| !text.is_empty()));
}

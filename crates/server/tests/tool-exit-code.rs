#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::{BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use support::flow::{create_conversation, journal, page, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn exit_codes(page: &BlockPage) -> Vec<Option<i32>> {
    page.blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::Tool { facts, .. } => Some(facts.exit_code),
            _ => None,
        })
        .collect()
}

async fn run_commands(dir: &std::path::Path) -> (TestServer, ConversationId) {
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Bash", r#"{"command":"false"}"#)
            .tool_exit("t1", 2)
            .tool_result("t1", true, "nope")
            .tool_call("t2", "Bash", r#"{"command":"true"}"#)
            .tool_result("t2", false, "fine")
            .completed(),
    );

    let server = TestServer::start(dir, adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "run").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    (server, conversation)
}

#[tokio::test]
async fn an_exit_code_the_agent_reports_lands_on_its_tool_block_and_event() {
    let dir = tempfile::tempdir().unwrap();
    let (server, conversation) = run_commands(dir.path()).await;
    let client = server.client();

    /* a page lists the newest block first */
    assert_eq!(
        exit_codes(&page(&client, conversation).await),
        vec![None, Some(2)]
    );

    let codes: Vec<Option<i32>> = journal(&client)
        .await
        .iter()
        .filter_map(|envelope| match &envelope.event {
            Event::RunToolResult(result) => Some(result.exit_code),
            _ => None,
        })
        .collect();

    assert_eq!(codes, vec![Some(2), None]);
}

#[tokio::test]
async fn rebuilding_from_the_journal_keeps_the_exit_code() {
    let dir = tempfile::tempdir().unwrap();
    let (server, conversation) = run_commands(dir.path()).await;

    server.stop();
    database(dir.path())
        .execute_batch("DELETE FROM block_search; DELETE FROM blocks")
        .unwrap();

    let args: [&std::ffi::OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];

    assert!(support::binary::markhor_cli(&args).await.status.success());

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(
        exit_codes(&page(&server.client(), conversation).await),
        vec![None, Some(2)]
    );
}

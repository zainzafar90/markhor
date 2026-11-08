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

const EMPTY_READ: &str = r#"{"file_path":""}"#;
const NAMED_READ: &str = r#"{"file_path":"/w/a.ts"}"#;

fn tools(page: &BlockPage) -> Vec<(String, String, Option<String>)> {
    page.blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::Tool {
                name,
                input_preview,
                facts,
                ..
            } => Some((name.clone(), input_preview.clone(), facts.target.clone())),
            _ => None,
        })
        .collect()
}

async fn run_update(dir: &std::path::Path) -> (TestServer, ConversationId) {
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Read", EMPTY_READ)
            .tool_update("t1", "Read", NAMED_READ)
            .tool_result("t1", false, "ok")
            .completed(),
    );

    let server = TestServer::start(dir, adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "read").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    (server, conversation)
}

fn expected() -> Vec<(String, String, Option<String>)> {
    vec![(
        "Read".to_owned(),
        NAMED_READ.to_owned(),
        Some("/w/a.ts".to_owned()),
    )]
}

#[tokio::test]
async fn a_tool_update_changes_the_block_in_place_and_journals_the_new_call() {
    let dir = tempfile::tempdir().unwrap();
    let (server, conversation) = run_update(dir.path()).await;
    let client = server.client();

    assert_eq!(tools(&page(&client, conversation).await), expected());

    let previews: Vec<String> = journal(&client)
        .await
        .iter()
        .filter_map(|envelope| match &envelope.event {
            Event::RunToolCall(call) => Some(call.input_preview.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(previews, [EMPTY_READ, NAMED_READ]);
}

#[tokio::test]
async fn rebuilding_replays_a_tool_update_over_the_first_call() {
    let dir = tempfile::tempdir().unwrap();
    let (server, conversation) = run_update(dir.path()).await;

    server.stop();

    let conn = database(dir.path());

    conn.execute_batch("DELETE FROM block_search; DELETE FROM blocks")
        .unwrap();
    drop(conn);

    let args: [&std::ffi::OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = support::binary::markhor_cli(&args).await;

    assert!(output.status.success());

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(
        tools(&page(&server.client(), conversation).await),
        expected()
    );
}

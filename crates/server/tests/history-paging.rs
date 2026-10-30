#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::{BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;

use support::flow::{create_conversation, journal, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn large_tool_input_and_output_go_to_blobs() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let big_input = format!("{{\"text\":\"{}\"}}", "i".repeat(9000));
    let big_output = "o".repeat(10_000);

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Bash", &big_input)
            .tool_result("t1", true, &big_output)
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "tools").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let blocks = page(&client, conversation).await.blocks;
    let tool = blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::Tool {
                input_preview,
                output_preview,
                blob_id,
                is_error,
                ..
            } => Some((
                input_preview.clone(),
                output_preview.clone(),
                blob_id.clone(),
                *is_error,
            )),
            _ => None,
        })
        .unwrap();

    assert_eq!(tool.0.len(), 4096);
    assert_eq!(tool.1.as_ref().unwrap().len(), 4096);
    assert_eq!(tool.3, Some(true));

    let blob_id = tool.2.expect("output blob");
    let blob = client.get(&format!("/v1/blobs/{}", blob_id.0)).await;

    assert_eq!(blob.status, 200);
    assert_eq!(blob.body, big_output);
    assert_eq!(client.get("/v1/blobs/missing-id").await.status, 404);
    assert_eq!(client.get("/v1/blobs/..%2Fetc").await.status, 400);
}

#[tokio::test]
async fn text_deltas_are_coalesced() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let mut script = Script::new().session();

    for _ in 0..500 {
        script = script.text("0123456789");
    }

    adapter.push_script(script.completed());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "chatty").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let texts: Vec<String> = journal(&client)
        .await
        .into_iter()
        .filter_map(|event| match event.event {
            Event::RunText { text, .. } => Some(text),
            _ => None,
        })
        .collect();

    assert!(texts.len() <= 5, "500 deltas became {} events", texts.len());
    assert!(texts.iter().all(|text| text.len() <= 2048 + 10));
    assert_eq!(texts.concat(), "0123456789".repeat(500));
}

#[tokio::test]
async fn pages_are_newest_first_and_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let mut last = None;

    for index in 0..30 {
        last = Some(send_new(&client, conversation, &format!("message {index}")).await);
    }

    wait_status(
        &client,
        conversation,
        last.unwrap(),
        CommandStatus::Completed,
    )
    .await;

    let path = format!("/v1/conversations/{conversation}/blocks");
    let first: BlockPage = client.get(&format!("{path}?limit=25")).await.json();
    let ordinals: Vec<u64> = first.blocks.iter().map(|block| block.ordinal).collect();

    assert_eq!(first.blocks.len(), 25);
    assert!(
        ordinals.windows(2).all(|pair| pair[0] == pair[1] + 1),
        "newest first, contiguous"
    );

    let before = first.next_before.unwrap();
    let second: BlockPage = client
        .get(&format!("{path}?before={before}&limit=100"))
        .await
        .json();

    assert_eq!(second.blocks[0].ordinal, before - 1);
    assert_eq!(second.next_before, None);
    assert_eq!(
        first.blocks.len() + second.blocks.len(),
        90,
        "user, text and status per turn"
    );
    assert_eq!(client.get(&format!("{path}?limit=101")).await.status, 400);
    assert_eq!(client.get(&format!("{path}?limit=0")).await.status, 400);
    assert_eq!(client.get(&format!("{path}?before=abc")).await.status, 400);

    let literal: BlockPage = client
        .get(&format!("{path}?before=&limit=100"))
        .await
        .json();

    assert_eq!(
        literal.blocks[0].ordinal, first.blocks[0].ordinal,
        "empty before is the newest page"
    );
}

#[tokio::test]
async fn a_page_never_exceeds_256_kib() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let chunk = "x".repeat(20 * 1024);
    let mut script = Script::new().session();

    for index in 0..30 {
        script = script
            .text(&chunk)
            .tool_call(&format!("t{index}"), "Read", "{}");
    }

    adapter.push_script(script.completed());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "big").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let reply = client
        .get(&format!("/v1/conversations/{conversation}/blocks"))
        .await;
    let page: BlockPage = reply.json();

    assert!(
        reply.body.len() <= 256 * 1024,
        "page is {} bytes",
        reply.body.len()
    );
    assert!(page.blocks.len() < 62);
    assert!(page.next_before.is_some(), "the rest is one page away");
}

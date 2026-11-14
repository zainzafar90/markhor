#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::attachment::AttachmentRef;
use markhor_contract::block::{BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::tool_image::ToolImage;
use support::attachment::{PNG, get_bytes};
use support::binary::{markhor_cli, text};
use support::flow::{create_conversation, journal, page, send_new, wait_status};
use support::server::TestServer;

fn image(media_type: &str, data: &[u8]) -> ToolImage {
    ToolImage {
        media_type: media_type.to_owned(),
        data: data.to_vec(),
    }
}

fn kept_by_tool(page: &BlockPage, wanted: &str) -> Vec<AttachmentRef> {
    page.blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::Tool {
                tool_id, images, ..
            } if tool_id == wanted => Some(images.clone()),
            _ => None,
        })
        .unwrap()
}

async fn run_read(dir: &std::path::Path) -> (TestServer, ConversationId) {
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Read", r#"{"file_path":"/tmp/shot.png"}"#)
            .tool_images(
                "t1",
                vec![
                    image("image/png", PNG),
                    image("image/png", b"plain text named png"),
                ],
            )
            .tool_result("t1", false, "")
            .tool_call("t2", "Read", r#"{"file_path":"/tmp/notes.txt"}"#)
            .tool_result("t2", false, "notes")
            .completed(),
    );

    let server = TestServer::start(dir, adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "look").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    (server, chat)
}

#[tokio::test]
async fn a_tool_image_is_kept_served_and_journaled_and_a_plain_result_has_none() {
    let dir = tempfile::tempdir().unwrap();
    let (server, chat) = run_read(dir.path()).await;
    let client = server.client();
    let blocks = page(&client, chat).await;
    let kept = kept_by_tool(&blocks, "t1");

    assert_eq!(kept.len(), 1, "the text file named png is dropped");
    assert_eq!(kept[0].mime, "image/png");
    assert!(kept_by_tool(&blocks, "t2").is_empty());

    let path = format!("/v1/attachments/{}/content", kept[0].attachment_id);
    let (code, _, bytes) = get_bytes(&client, &path).await;

    assert_eq!((code, bytes.as_slice()), (200, PNG));

    let events = journal(&client).await;
    let results: Vec<usize> = events
        .iter()
        .filter_map(|envelope| match &envelope.event {
            Event::RunToolResult(result) => Some(result.images.len()),
            _ => None,
        })
        .collect();

    assert_eq!(results, vec![1, 0]);
}

#[tokio::test]
async fn a_rebuild_restores_the_kept_images_from_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let (server, chat) = run_read(dir.path()).await;
    let before = kept_by_tool(&page(&server.client(), chat).await, "t1");

    server.stop();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let after = kept_by_tool(&page(&server.client(), chat).await, "t1");

    assert_eq!(after, before);
}

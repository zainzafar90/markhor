#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::bookmark::{BookmarkList, BookmarkReply};
use markhor_contract::event::Event;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::bookmark::{block_id, bookmark, chat_with_turns, turns};
use support::flow::{journal, of_type, page};
use support::server::TestServer;

#[tokio::test]
async fn a_bookmark_is_stored_once_journaled_once_and_shown_on_the_block() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (id, commands) = chat_with_turns(&client, 2).await;
    let target = block_id(commands[0]);
    let (status, first) = bookmark(&client, id, &target, true).await;
    let (_, again) = bookmark(&client, id, &target, true).await;
    let first: BookmarkReply = serde_json::from_value(first).unwrap();

    assert_eq!(status, 200);
    assert!(first.bookmarked && !first.replayed);
    assert_eq!(again["replayed"], json!(true));

    let marked = of_type(&journal(&client).await, "message.bookmarked")
        .into_iter()
        .map(|envelope| envelope.event.clone())
        .collect::<Vec<_>>();

    assert_eq!(marked.len(), 1, "the same state again journals nothing");
    assert!(matches!(
        &marked[0],
        Event::MessageBookmarked {
            bookmarked: true,
            ..
        }
    ));

    let flags: Vec<(String, bool, bool)> = page(&client, id)
        .await
        .blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::UserText {
                text,
                bookmarked,
                sent_at,
                ..
            } => Some((text.clone(), *bookmarked, sent_at.is_some())),
            _ => None,
        })
        .collect();

    assert_eq!(
        flags,
        [
            ("prompt 1".to_owned(), false, true),
            ("prompt 0".to_owned(), true, true)
        ]
    );
    server.stop();
}

#[tokio::test]
async fn the_minimap_flags_a_group_that_holds_a_bookmark() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (id, commands) = chat_with_turns(&client, 4).await;

    bookmark(&client, id, &block_id(commands[2]), true).await;

    let grouped = turns(&client, id, 2).await;
    let flags: Vec<bool> = grouped
        .groups
        .iter()
        .map(|group| group.bookmarked)
        .collect();

    assert_eq!(flags, [false, true], "turns 3 and 4 share the second slot");

    bookmark(&client, id, &block_id(commands[2]), false).await;

    let cleared = turns(&client, id, 2).await;

    assert!(cleared.groups.iter().all(|group| !group.bookmarked));
    server.stop();
}

#[tokio::test]
async fn the_list_is_newest_bookmark_first_with_the_prompt_line() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (id, commands) = chat_with_turns(&client, 3).await;

    bookmark(&client, id, &block_id(commands[0]), true).await;
    bookmark(&client, id, &block_id(commands[2]), true).await;

    let list: BookmarkList = client
        .get(&format!("/v1/conversations/{id}/bookmarks"))
        .await
        .json();
    let prompts: Vec<&str> = list
        .bookmarks
        .iter()
        .map(|entry| entry.prompt.as_str())
        .collect();

    assert_eq!(prompts, ["prompt 2", "prompt 0"]);
    assert!(list.bookmarks[0].ordinal > list.bookmarks[1].ordinal);
    server.stop();
}

#[tokio::test]
async fn only_user_messages_of_this_chat_can_be_bookmarked() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (id, commands) = chat_with_turns(&client, 1).await;
    let (other, other_commands) = chat_with_turns(&client, 1).await;
    let reply = page(&client, id)
        .await
        .blocks
        .into_iter()
        .find(|block| matches!(block.kind, BlockKind::AssistantText { .. }))
        .unwrap();
    let missing = block_id(CommandId::new_v7());
    let foreign = block_id(other_commands[0]);

    for target in [reply.block_id.0, missing, foreign] {
        let (status, _) = bookmark(&client, id, &target, true).await;

        assert_eq!(status, 404, "{target}");
    }

    assert_eq!(
        bookmark(&client, other, &block_id(commands[0]), true)
            .await
            .0,
        404
    );
    assert!(of_type(&journal(&client).await, "message.bookmarked").is_empty());
    server.stop();
}

#[tokio::test]
async fn bookmarks_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (id, commands) = chat_with_turns(&client, 2).await;

    bookmark(&client, id, &block_id(commands[1]), true).await;
    server.stop();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let grouped = turns(&client, id, 10).await;
    let flags: Vec<bool> = grouped
        .groups
        .iter()
        .map(|group| group.bookmarked)
        .collect();

    assert_eq!(flags, [false, true]);
    server.stop();
}

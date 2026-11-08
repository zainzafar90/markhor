#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::chat_find::ChatFindResults;
use markhor_contract::event::Event;
use markhor_contract::ids::CommandId;
use markhor_contract::search::SearchResults;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{journal, of_type};
use support::rewind::{preview, rewind, shown};
use support::server::TestServer;

#[tokio::test]
async fn find_and_palette_search_skip_folded_turns() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let expected = shown(&client, chat).await;

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    let found: ChatFindResults = client
        .get(&format!("/v1/conversations/{chat}/find?q=prompt"))
        .await
        .json();
    let searched: SearchResults = client.get("/v1/search?q=prompt").await.json();

    assert_eq!(found.counts.iter().sum::<u32>(), 2, "prompt 0 and its echo");
    assert!(
        searched
            .hits
            .iter()
            .all(|hit| hit.ordinal < found.newest_ordinal)
    );
    assert_eq!(searched.hits.len(), 2);
    server.stop();
}

#[tokio::test]
async fn a_chat_with_no_project_says_files_do_not_apply() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let seen = preview(&client, chat, &block_id(commands[1])).await;

    assert_eq!(seen.value()["files"]["state"], "unavailable");
    assert_eq!(seen.value()["files"]["not_applicable"], true);
    server.stop();
}

#[tokio::test]
async fn the_rewind_is_journaled_once_with_the_cut_it_stored() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let id = CommandId::new_v7();

    rewind(&client, chat, id, &block_id(commands[1]), expected, None).await;
    rewind(&client, chat, id, &block_id(commands[1]), expected, None).await;

    let events = journal(&client).await;
    let rewound = of_type(&events, "conversation.rewound");

    assert_eq!(rewound.len(), 1);
    assert!(matches!(
        &rewound[0].event,
        Event::ConversationRewound(done) if done.rewind_id == id.0 && done.turns == 1 && done.cut.is_some()
    ));
    server.stop();
}

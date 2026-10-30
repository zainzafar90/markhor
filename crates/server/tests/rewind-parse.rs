#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::CommandId;
use markhor_contract::rewind::{RewindPreview, RewindReply, RewindStateReply, RewindUndone};

use support::bookmark::{block_id, chat_with_turns};
use support::rewind::{preview, rewind, rewind_state, shown, undo};
use support::server::TestServer;

#[tokio::test]
async fn every_reply_parses_as_its_contract_type() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let id = CommandId::new_v7();
    let block = block_id(commands[1]);
    let seen: RewindPreview = preview(&client, chat, &block).await.json();
    let made: RewindReply = rewind(&client, chat, id, &block, expected, None)
        .await
        .json();
    let state: RewindStateReply =
        serde_json::from_value(rewind_state(&client, chat).await).unwrap();
    let undone: RewindUndone = undo(&client, chat, &id.to_string()).await.json();

    assert_eq!(seen.turns, 1);
    assert_eq!(made.state.rewind_id, id.0);
    assert_eq!(state.rewind.map(|each| each.undoable), Some(true));
    assert_eq!(undone.rewind_id, id.0);
    server.stop();
}

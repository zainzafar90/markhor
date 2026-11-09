#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::session_cut::StoredCut;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{journal, of_type};
use support::rewind::fork;
use support::server::TestServer;

#[tokio::test]
async fn a_mid_chat_fork_asks_for_the_cut_with_the_kept_run_and_every_later_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let runs: Vec<_> = adapter.starts().iter().map(|start| start.run_id).collect();

    assert_eq!(
        fork(
            &client,
            chat,
            ConversationId::new_v7(),
            &block_id(commands[0])
        )
        .await
        .status,
        201
    );

    let asked = adapter.cuts.queries();

    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].kept_run, Some(runs[0]));
    assert_eq!(asked[0].drops_run, runs[1]);
    assert_eq!(asked[0].later_runs, vec![runs[1], runs[2]]);
    server.stop();
}

#[tokio::test]
async fn a_fork_whose_kept_turn_has_no_successor_pins_the_kept_tail() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let first_run = adapter.starts()[0].run_id;

    adapter.leave_boundary_open();
    fork(
        &client,
        chat,
        ConversationId::new_v7(),
        &block_id(commands[0]),
    )
    .await;

    let events = journal(&client).await;
    let forked = of_type(&events, "conversation.forked");
    let Event::ConversationForked(done) = &forked[0].event else {
        panic!("not a fork event: {:?}", forked[0].event);
    };
    let Some(StoredCut::Fork { cut, .. }) = &done.cut else {
        panic!("the fork holds no native cut: {:?}", done.cut);
    };

    assert_eq!(cut.drops_run, None);
    assert_eq!(cut.keep_until, Some(format!("fake-tail:{first_run}")));
    server.stop();
}

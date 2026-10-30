#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::CutError;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::session_cut::StoredCut;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{journal, of_type, send_new, wait_status};
use support::rewind::{fork, rewind, shown};
use support::server::TestServer;

#[tokio::test]
async fn a_latest_turn_fork_pins_the_tail_so_a_later_source_turn_never_reaches_it() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let copy = ConversationId::new_v7();
    let session = adapter.starts()[1].native_session_id.clone();
    let second_run = adapter.starts()[1].run_id;

    assert_eq!(
        fork(&client, chat, copy, &block_id(commands[1]))
            .await
            .status,
        201
    );

    let later = send_new(&client, chat, "later in the source").await;

    wait_status(&client, chat, later, CommandStatus::Completed).await;

    let third_run = adapter.starts()[2].run_id;
    let next = send_new(&client, copy, "in the fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let forked = adapter.starts().pop().unwrap();
    let cut = forked.cut.unwrap();
    let pinned = cut.keep_until.unwrap();

    assert_eq!(forked.conversation_id, copy);
    assert!(forked.resume);
    assert_eq!(forked.native_session_id, session);
    assert_eq!(cut.drops_run, None);
    assert_eq!(pinned, format!("fake-tail:{second_run}"));
    assert!(!pinned.contains(&third_run.to_string()));

    let asked = adapter.cuts.tails();

    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].run_id, second_run);
    assert_eq!(asked[0].native_session_id, session);
    server.stop();
}

#[tokio::test]
async fn a_fork_with_no_next_run_stores_its_tail_at_fork_time_before_any_send() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let copy = ConversationId::new_v7();
    let session = adapter.starts()[1].native_session_id.clone();
    let second_run = adapter.starts()[1].run_id;

    fork(&client, chat, copy, &block_id(commands[1])).await;

    let events = journal(&client).await;
    let forked = of_type(&events, "conversation.forked");
    let Event::ConversationForked(done) = &forked[0].event else {
        panic!("not a fork event: {:?}", forked[0].event);
    };
    let Some(StoredCut::Fork {
        source_session_id,
        cut,
    }) = &done.cut
    else {
        panic!("the fork holds no native cut: {:?}", done.cut);
    };

    assert_eq!(*source_session_id, session);
    assert_eq!(cut.drops_run, None);
    assert_eq!(cut.keep_until, Some(format!("fake-tail:{second_run}")));
    assert_eq!(adapter.starts().len(), 2, "the fork has not run yet");
    server.stop();
}

#[tokio::test]
async fn a_fork_fails_closed_when_the_agent_cannot_pin_its_tail() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;

    adapter.refuse_cuts(Some(CutError::Unreadable(
        "the history is unreadable".to_owned(),
    )));

    let reply = fork(
        &client,
        chat,
        ConversationId::new_v7(),
        &block_id(commands[1]),
    )
    .await;

    assert_eq!(reply.status, 422);
    assert_eq!(reply.value()["error"], "unsupported");
    assert!(
        reply.body.contains("the history is unreadable"),
        "{}",
        reply.body
    );
    assert!(of_type(&journal(&client).await, "conversation.forked").is_empty());
    server.stop();
}

#[tokio::test]
async fn a_fork_of_a_rewound_unsent_chat_keeps_the_rewind_cut_and_asks_for_no_tail() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let copy = ConversationId::new_v7();
    let dropped = adapter.starts()[2].run_id;
    let expected = shown(&client, chat).await;

    assert_eq!(
        rewind(
            &client,
            chat,
            CommandId::new_v7(),
            &block_id(commands[2]),
            expected,
            None
        )
        .await
        .status,
        200
    );
    assert_eq!(
        fork(&client, chat, copy, &block_id(commands[1]))
            .await
            .status,
        201
    );

    let next = send_new(&client, copy, "in the fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let cut = adapter.starts().pop().unwrap().cut.unwrap();

    assert_eq!(cut.drops_run, Some(dropped));
    assert_eq!(cut.keep_until, Some(format!("fake-cut:{dropped}")));
    assert!(adapter.cuts.tails().is_empty());
    server.stop();
}

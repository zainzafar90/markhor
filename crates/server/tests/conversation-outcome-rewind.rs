#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::{CommandId, ConversationId};

use support::binary::markhor_cli;
use support::bookmark::block_id;
use support::client::Client;
use support::control::resume;
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::rewind::{rewind, shown, undo};
use support::server::TestServer;

async fn last_status(client: &Client, id: ConversationId) -> Option<RunEndStatus> {
    let reply = client
        .send(
            "GET",
            "/v1/conversations",
            &[("Accept", "application/json; markhor-summary=1")],
            None,
        )
        .await;
    let list: ConversationList = reply.json();

    list.conversations
        .into_iter()
        .find(|item| item.conversation_id == id)
        .and_then(|item| item.last_run_outcome)
        .map(|outcome| outcome.status)
}

/* a failed first turn, then a completed second */
async fn failed_then_completed(
    client: &Client,
    adapter: &FakeAdapter,
) -> (ConversationId, CommandId) {
    let id = create_conversation(client).await;

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let first = send_new(client, id, "first").await;

    wait_status(client, id, first, CommandStatus::Failed).await;
    assert_eq!(resume(client, id).await, 200);

    let second = send_new(client, id, "second").await;

    wait_status(client, id, second, CommandStatus::Completed).await;

    (id, second)
}

#[tokio::test]
async fn a_rewound_end_is_not_the_outcome_until_the_rewind_is_undone() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.track_native_turns();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, second) = failed_then_completed(&client, &adapter).await;
    let rewind_id = CommandId::new_v7();
    let expected = shown(&client, chat).await;

    assert_eq!(
        last_status(&client, chat).await,
        Some(RunEndStatus::Completed)
    );
    rewind(&client, chat, rewind_id, &block_id(second), expected, None).await;
    assert_eq!(last_status(&client, chat).await, Some(RunEndStatus::Failed));

    undo(&client, chat, &rewind_id.to_string()).await;
    assert_eq!(
        last_status(&client, chat).await,
        Some(RunEndStatus::Completed)
    );

    let expected = shown(&client, chat).await;

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;
    server.stop();
    database(dir.path())
        .execute_batch("UPDATE blocks SET rewind_id = NULL;")
        .unwrap();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];

    assert!(markhor_cli(&args).await.status.success());

    let server = TestServer::start(dir.path(), adapter);

    assert_eq!(
        last_status(&server.client(), chat).await,
        Some(RunEndStatus::Failed)
    );
}

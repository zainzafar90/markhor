#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::approval::{ask, wait_approval};
use support::bookmark::{block_id, chat_with_turns};
use support::flow::{create_conversation, send, send_new, wait_status};
use support::rewind::{rewind, shown};
use support::server::TestServer;
use support::share::{markdown, request, share};

#[tokio::test]
async fn rewound_turns_never_appear() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.contains("prompt 0"));
    assert!(
        !text.contains("prompt 1") && !text.contains("prompt 2"),
        "{text}"
    );
    assert_eq!(export.turns, 1);
}

#[tokio::test]
async fn queued_messages_never_appear() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .delay_ms(700)
            .text("slow")
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let (one, two) = (CommandId::new_v7(), CommandId::new_v7());

    assert_eq!(send(&client, chat, one, "first").await.status, 201);
    wait_status(&client, chat, one, CommandStatus::Running).await;

    assert_eq!(send(&client, chat, two, "still waiting").await.status, 201);

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.contains("> first"), "{text}");
    assert!(!text.contains("still waiting"), "{text}");
}

#[tokio::test]
async fn approval_requests_never_appear() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("before the ask")
            .approval_unanswered(ask("a1")),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "touch a file").await;
    wait_approval(&client, chat).await;

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.contains("before the ask"), "{text}");
    assert!(!text.contains("markhor-approval-test"), "{text}");
}

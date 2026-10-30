#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{APPROVAL_DIRECTIVE, Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::{ApprovalId, CommandId, ConversationId};

use support::approval::{approval_status, ask, decide, resolutions, wait_approval};
use support::binary::spawn_markhor;
use support::client::Client;
use support::control::starts_of;
use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};
use support::server::TestServer;

/* after a restart: expired, unknown, never resent */
async fn assert_recovered(
    client: &Client,
    conversation: ConversationId,
    command: CommandId,
    approval_id: ApprovalId,
) {
    assert_eq!(
        command_status(client, conversation, command).await,
        CommandStatus::DispatchUnknown
    );
    assert_eq!(
        approval_status(client, conversation).await,
        ApprovalStatus::Expired
    );

    let events = journal(client).await;

    assert_eq!(
        resolutions(&events),
        vec![(approval_id, ApprovalStatus::Expired)]
    );
    assert_eq!(for_command(&events, "run.started", command), 1);
    assert_eq!(for_command(&events, "run.dispatch_unknown", command), 1);

    let late = decide(client, approval_id, "allow").await;

    assert_eq!(late.status, 409, "{}", late.body);
}

#[tokio::test]
async fn an_in_process_crash_expires_the_pending_approval_at_boot() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let done = Script::new().completed();

    adapter.push_script(
        Script::new()
            .session()
            .approval(ask("a1"), done.clone(), done),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "pending at crash").await;
    let approval_id = wait_approval(&client, conversation).await;

    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());

    assert_recovered(&server.client(), conversation, command, approval_id).await;
    assert_eq!(starts_of(&adapter, "pending at crash"), 1);
    assert!(adapter.decisions().is_empty());
}

#[tokio::test]
async fn kill_9_with_a_pending_approval_expires_it_after_boot() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = spawn_markhor(dir.path()).await;
    let client = first.client.clone();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &format!("{APPROVAL_DIRECTIVE} go")).await;
    let approval_id = wait_approval(&client, conversation).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    first.child.kill().await.unwrap();

    let second = spawn_markhor(dir.path()).await;

    assert_recovered(&second.client, conversation, command, approval_id).await;
}

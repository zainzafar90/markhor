#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::CommandId;
use markhor_contract::write::ApprovalReply;
use serde_json::json;

use support::approval::{approval_status, ask, decide, resolutions, wait_approval};
use support::flow::{create_conversation, journal, send_new, wait_status};
use support::server::TestServer;

fn waiting_turn() -> Script {
    let done = Script::new().completed();

    Script::new()
        .session()
        .approval(ask("a1"), done.clone(), done)
}

#[tokio::test]
async fn two_devices_answer_at_once_and_exactly_one_wins() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(waiting_turn());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "race").await;
    let approval_id = wait_approval(&client, conversation).await;
    let (allow, deny) = tokio::join!(
        decide(&client, approval_id, "allow"),
        decide(&client, approval_id, "deny")
    );
    let (winner, loser, allowed) = match allow.status {
        200 => (allow, deny, true),
        _ => (deny, allow, false),
    };

    assert_eq!(winner.status, 200, "{}", winner.body);
    assert_eq!(loser.status, 409, "{}", loser.body);
    assert_eq!(loser.value()["error"], "approval_resolved");
    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let won = winner.json::<ApprovalReply>().status;
    let events = journal(&client).await;

    assert_eq!(resolutions(&events), vec![(approval_id, won)]);
    assert_eq!(approval_status(&client, conversation).await, won);
    assert_eq!(adapter.decisions().len(), 1);
    assert_eq!(adapter.decisions()[0].answer.allows(), allowed);
}

#[tokio::test]
async fn a_run_that_ends_while_asking_expires_the_approval() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .approval_unanswered(ask("a1"))
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "ends early").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let approval_id = wait_approval(&client, conversation).await;

    assert_eq!(
        approval_status(&client, conversation).await,
        ApprovalStatus::Expired
    );

    let late = decide(&client, approval_id, "allow").await;

    assert_eq!(late.status, 409, "{}", late.body);
    assert_eq!(late.value()["error"], "approval_resolved");
    assert_eq!(
        resolutions(&journal(&client).await),
        vec![(approval_id, ApprovalStatus::Expired)]
    );
    assert!(adapter.decisions().is_empty());
}

#[tokio::test]
async fn a_decision_after_the_adapter_left_expires() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .approval_unanswered(ask("a1"))
            .drop_decisions()
            .hang(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "adapter leaves").await;
    let approval_id = wait_approval(&client, conversation).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;

    let reply = decide(&client, approval_id, "allow").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        reply.json::<ApprovalReply>().status,
        ApprovalStatus::Expired
    );
    assert_eq!(
        approval_status(&client, conversation).await,
        ApprovalStatus::Expired
    );
    assert_eq!(
        resolutions(&journal(&client).await),
        vec![
            (approval_id, ApprovalStatus::Allowed),
            (approval_id, ApprovalStatus::Expired)
        ]
    );
    assert_eq!(decide(&client, approval_id, "allow").await.status, 409);
}

#[tokio::test]
async fn an_interrupt_leaves_the_approval_to_the_run_end() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(waiting_turn());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "interrupt me").await;
    let approval_id = wait_approval(&client, conversation).await;
    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": adapter.starts()[0].run_id,
    });
    let path = format!("/v1/conversations/{conversation}/commands");

    assert_eq!(client.post(&path, &interrupt).await.status, 201);
    wait_status(&client, conversation, command, CommandStatus::Interrupted).await;
    assert_eq!(
        resolutions(&journal(&client).await),
        vec![(approval_id, ApprovalStatus::Expired)]
    );
    assert!(adapter.decisions().is_empty());
}

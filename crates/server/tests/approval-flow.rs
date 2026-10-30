#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::ApprovalDecision;
use markhor_contract::block::{BlockKind, ConversationStatus};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::{ApprovalId, ConversationId};
use markhor_contract::write::ApprovalReply;

use support::approval::{approval_status, ask, decide, resolutions, wait_approval};
use support::client::Client;
use support::control::queue_state;
use support::flow::{create_conversation, journal, of_type, page, send_new, wait_status};
use support::server::TestServer;

fn branching_turn() -> Script {
    let allow = Script::new().text("ran it").completed();
    let deny = Script::new().text("refused").completed();

    Script::new()
        .session()
        .text("before")
        .approval(ask("a1"), allow, deny)
}

struct Asked {
    _dir: tempfile::TempDir,
    _server: TestServer,
    adapter: Arc<FakeAdapter>,
    client: Client,
    conversation: ConversationId,
    command: markhor_contract::ids::CommandId,
    approval_id: ApprovalId,
}

async fn asked() -> Asked {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(branching_turn());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "needs a tool").await;
    let approval_id = wait_approval(&client, conversation).await;

    Asked {
        _dir: dir,
        _server: server,
        adapter,
        client,
        conversation,
        command,
        approval_id,
    }
}

async fn texts(client: &Client, conversation: ConversationId) -> Vec<String> {
    page(client, conversation)
        .await
        .blocks
        .into_iter()
        .rev()
        .map(|block| match block.kind {
            BlockKind::AssistantText { text } => text,
            BlockKind::Approval { status, .. } => format!("approval:{status:?}"),
            _ => String::new(),
        })
        .filter(|label| !label.is_empty())
        .collect()
}

async fn answer_and_finish(decision: &str, allow: bool, status: ApprovalStatus, after: &str) {
    let run = asked().await;
    let (client, conversation) = (&run.client, run.conversation);

    assert_eq!(
        queue_state(client, conversation).await.0,
        ConversationStatus::NeedsAttention
    );

    let reply = decide(client, run.approval_id, decision).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.json::<ApprovalReply>().status, status);
    wait_status(client, conversation, run.command, CommandStatus::Completed).await;

    let received = ApprovalDecision {
        native_id: "a1".to_owned(),
        allow,
    };

    assert_eq!(run.adapter.decisions(), vec![received]);
    assert_eq!(
        texts(client, conversation).await,
        vec![
            "before".to_owned(),
            format!("approval:{status:?}"),
            after.to_owned()
        ]
    );

    let events = journal(client).await;

    assert_eq!(of_type(&events, "run.approval_requested").len(), 1);
    assert_eq!(resolutions(&events), vec![(run.approval_id, status)]);
    assert_eq!(
        queue_state(client, conversation).await.0,
        ConversationStatus::Idle
    );
}

#[tokio::test]
async fn allow_reaches_the_adapter_and_the_run_continues() {
    answer_and_finish("allow", true, ApprovalStatus::Allowed, "ran it").await;
}

#[tokio::test]
async fn deny_reaches_the_adapter_and_the_run_continues() {
    answer_and_finish("deny", false, ApprovalStatus::Denied, "refused").await;
}

#[tokio::test]
async fn the_same_answer_twice_replays_and_a_different_one_conflicts() {
    let run = asked().await;
    let client = &run.client;

    assert_eq!(decide(client, run.approval_id, "allow").await.status, 200);

    let again = decide(client, run.approval_id, "allow").await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(
        again.json::<ApprovalReply>().status,
        ApprovalStatus::Allowed
    );

    let other = decide(client, run.approval_id, "deny").await;

    assert_eq!(other.status, 409);
    assert_eq!(other.value()["error"], "approval_resolved");
    wait_status(
        client,
        run.conversation,
        run.command,
        CommandStatus::Completed,
    )
    .await;
    assert_eq!(resolutions(&journal(client).await).len(), 1);
    assert_eq!(run.adapter.decisions().len(), 1);
}

#[tokio::test]
async fn unknown_approvals_and_bad_bodies_are_rejected() {
    let run = asked().await;
    let client = &run.client;
    let unknown = decide(client, ApprovalId::new_v7(), "allow").await;

    assert_eq!(unknown.status, 404);
    assert_eq!(unknown.value()["error"], "not_found");

    let bad = decide(client, run.approval_id, "always").await;

    assert_eq!(bad.status, 400, "{}", bad.body);
    assert_eq!(
        approval_status(client, run.conversation).await,
        ApprovalStatus::Pending
    );
}

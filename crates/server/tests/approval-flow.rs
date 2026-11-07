#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::adapter::{ApprovalAnswer, ApprovalDecision};
use markhor_contract::block::ConversationStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::ApprovalId;
use markhor_contract::write::ApprovalReply;

use support::approval::{approval_status, decide, resolutions};
use support::approval_run::{asked, texts};
use support::control::queue_state;
use support::flow::{journal, of_type, wait_status};

async fn answer_and_finish(
    decision: &str,
    answer: ApprovalAnswer,
    status: ApprovalStatus,
    after: &str,
) {
    let run = asked(answer == ApprovalAnswer::AllowSession).await;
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
        answer,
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
    answer_and_finish(
        "allow",
        ApprovalAnswer::Allow,
        ApprovalStatus::Allowed,
        "ran it",
    )
    .await;
}

#[tokio::test]
async fn deny_reaches_the_adapter_and_the_run_continues() {
    answer_and_finish(
        "deny",
        ApprovalAnswer::Deny,
        ApprovalStatus::Denied,
        "refused",
    )
    .await;
}

#[tokio::test]
async fn allow_session_on_a_rememberable_request_is_recorded_and_delivered() {
    answer_and_finish(
        "allow_session",
        ApprovalAnswer::AllowSession,
        ApprovalStatus::AllowedSession,
        "ran it",
    )
    .await;
}

#[tokio::test]
async fn allow_session_on_a_plain_request_is_recorded_as_allowed() {
    let run = asked(false).await;
    let reply = decide(&run.client, run.approval_id, "allow_session").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        reply.json::<ApprovalReply>().status,
        ApprovalStatus::Allowed
    );
    wait_status(
        &run.client,
        run.conversation,
        run.command,
        CommandStatus::Completed,
    )
    .await;

    let received = run.adapter.decisions();

    assert_eq!(received.len(), 1);
    assert_eq!(received[0].answer, ApprovalAnswer::Allow);
}

#[tokio::test]
async fn the_same_answer_twice_replays_and_a_different_one_conflicts() {
    let run = asked(false).await;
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
    let run = asked(false).await;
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

use super::session_demo_kit::{card_titled, demo};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{AskKind, ConnectionState};
use crate::ffi::ffi_records_ask::{AllowBlock, AnswerInput};
use crate::ffi::ffi_records_inbox::CardStatus;

#[tokio::test]
async fn a_short_approval_can_be_allowed_only_after_it_was_shown_whole() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let ask = card.ask.clone().unwrap();

    assert_eq!(ask.kind, AskKind::Approval);
    assert_eq!(ask.label, "Run a command");

    let blind = session
        .decide_approval("01920000-0000-7000-8000-00000000d001", true, None)
        .await;

    assert!(matches!(blind, Err(CoreError::Invalid { .. })));

    let detail = session.approval_detail(&card.id, None).await.unwrap();

    assert_eq!(detail.summary, "touch markhor-approval-test");
    assert!(detail.can_allow);
    assert_eq!(detail.allow_blocked, None);

    session
        .decide_approval(&detail.approval_id, true, None)
        .await
        .unwrap();
    session.refresh_list().await.unwrap();

    assert_eq!(
        card_titled(&session, "Dark mode toggle").status,
        CardStatus::Working
    );
}

#[tokio::test]
async fn an_approval_at_the_cap_is_deny_only() {
    let session = demo().await;
    let card = card_titled(&session, "Regenerate the lockfile");
    let detail = session.approval_detail(&card.id, None).await.unwrap();

    assert_eq!(detail.summary_bytes, 4096);
    assert_eq!(detail.origin.as_deref(), Some("Explore"));
    assert!(!detail.can_allow);
    assert_eq!(detail.allow_blocked, Some(AllowBlock::TooLong));
    assert!(
        session
            .decide_approval(&detail.approval_id, true, None)
            .await
            .is_err()
    );

    session
        .decide_approval(&detail.approval_id, false, None)
        .await
        .unwrap();
    session.refresh_list().await.unwrap();

    assert_eq!(
        card_titled(&session, "Regenerate the lockfile").status,
        CardStatus::Stopped
    );
}

#[tokio::test]
async fn nothing_can_be_allowed_while_the_connection_is_not_live() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let detail = session.approval_detail(&card.id, None).await.unwrap();

    session.set_connection(ConnectionState::Reconnecting);

    let blocked = session
        .decide_approval(&detail.approval_id, true, None)
        .await;

    assert!(matches!(blocked, Err(CoreError::Invalid { .. })));

    let again = session.approval_detail(&card.id, None).await.unwrap();

    assert_eq!(again.allow_blocked, Some(AllowBlock::NotLive));
}

#[tokio::test]
async fn a_decided_approval_is_not_pending_for_the_next_decision() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let detail = session.approval_detail(&card.id, None).await.unwrap();

    session
        .decide_approval(&detail.approval_id, false, None)
        .await
        .unwrap();

    let again = session
        .decide_approval(&detail.approval_id, false, None)
        .await;

    assert!(matches!(again, Err(CoreError::NotPending)));
    assert!(matches!(
        session.approval_detail(&card.id, None).await,
        Err(CoreError::NotPending)
    ));
}

#[tokio::test]
async fn a_question_is_read_then_answered_or_skipped() {
    let session = demo().await;
    let card = card_titled(&session, "Pick a test runner");
    let detail = session.question_detail(&card.id, None).await.unwrap();

    assert_eq!(detail.items[0].options.len(), 2);

    let empty = AnswerInput {
        item_id: "q1".into(),
        labels: vec!["  ".into()],
        other: None,
    };

    assert!(
        session
            .answer_question(&detail.question_id, vec![empty], None)
            .await
            .is_err()
    );

    let pick = AnswerInput {
        item_id: "q1".into(),
        labels: vec!["Vitest".into()],
        other: None,
    };

    session
        .answer_question(&detail.question_id, vec![pick], None)
        .await
        .unwrap();
    session.refresh_list().await.unwrap();

    assert_eq!(
        card_titled(&session, "Pick a test runner").status,
        CardStatus::Working
    );
    assert!(matches!(
        session.skip_question(&detail.question_id, None).await,
        Err(CoreError::NotPending)
    ));
}

use markhor_contract::ids::{ApprovalId, BlockId, QuestionId};

use super::*;

fn chat() -> ChatFacts {
    ChatFacts { archived: false }
}

fn ended(status: RunEndStatus) -> Event {
    Event::RunEnded {
        status,
        error: Some("secret path /home/zain/.ssh".to_owned()),
        reason: None,
        account: None,
    }
}

#[test]
fn a_finished_failed_or_waiting_run_pushes_a_neutral_title_and_a_short_status() {
    let id = ConversationId::new_v7();
    let approval = Event::RunApprovalRequested {
        approval_id: ApprovalId::new_v7(),
        tool_name: "Bash".to_owned(),
        summary: "rm -rf build".to_owned(),
        can_allow_session: false,
        origin: None,
    };
    let question = Event::RunQuestionAsked {
        question_id: QuestionId::new_v7(),
        questions: Vec::new(),
    };
    let unknown = Event::RunDispatchUnknown {
        reason: "timeout".to_owned(),
    };
    let body = |event: &Event| push_notice(id, event, &chat()).map(|n| n.body);

    assert_eq!(
        push_notice(id, &ended(RunEndStatus::Completed), &chat()),
        Some(PushNotice {
            conversation_id: Some(id),
            title: "Markhor".to_owned(),
            body: "Finished".to_owned(),
            tag: format!("markhor:{id}"),
        })
    );
    assert_eq!(body(&ended(RunEndStatus::Failed)).unwrap(), "Failed");
    assert_eq!(body(&approval).unwrap(), "Needs approval: Bash");
    assert_eq!(body(&question).unwrap(), "Needs an answer");
    assert_eq!(body(&unknown).unwrap(), "Needs attention");
}

#[test]
fn a_failed_run_never_puts_error_text_on_the_lock_screen() {
    let notice = push_notice(
        ConversationId::new_v7(),
        &ended(RunEndStatus::Failed),
        &chat(),
    )
    .unwrap();

    assert!(!notice.body.contains("ssh") && !notice.title.contains("ssh"));
}

fn schedule_notice(task: &str) -> PushNotice {
    PushNotice {
        conversation_id: None,
        title: "Nightly".to_owned(),
        body: "Missed".to_owned(),
        tag: format!("markhor:schedule:{task}"),
    }
}

#[test]
fn a_notice_without_a_chat_still_gets_a_valid_distinct_topic() {
    let first = schedule_notice("0194f3a0-1111-7000-8000-000000000001").topic();
    let second = schedule_notice("0194f3a0-1111-7000-8000-000000000002").topic();

    assert_eq!(first.len(), 32);
    assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(first, second);
}

#[test]
fn stopping_a_run_yourself_or_streaming_text_never_pushes() {
    let id = ConversationId::new_v7();
    let text = Event::RunText {
        block_id: BlockId("b".to_owned()),
        text: "hi".to_owned(),
    };

    assert_eq!(
        push_notice(id, &ended(RunEndStatus::Interrupted), &chat()),
        None
    );
    assert_eq!(push_notice(id, &text, &chat()), None);
}

#[test]
fn an_archived_chat_never_pushes() {
    let archived = ChatFacts { archived: true };

    assert_eq!(
        push_notice(
            ConversationId::new_v7(),
            &ended(RunEndStatus::Completed),
            &archived
        ),
        None
    );
}

#[test]
fn one_topic_per_chat_collapses_pending_pushes_and_only_finished_is_not_urgent() {
    let id = ConversationId::new_v7();
    let finished = push_notice(id, &ended(RunEndStatus::Completed), &chat()).unwrap();
    let failed = push_notice(id, &ended(RunEndStatus::Failed), &chat()).unwrap();

    assert_eq!(finished.topic(), failed.topic());
    assert_eq!(finished.topic().len(), 32);
    assert!(
        finished
            .topic()
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric())
    );
    assert!(!finished.urgent());
    assert!(failed.urgent());
}

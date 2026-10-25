use zenro_contract::ids::{ApprovalId, BlockId, QuestionId};

use super::*;

fn chat(title: &str) -> ChatFacts {
    ChatFacts {
        title: title.to_owned(),
        archived: false,
    }
}

fn ended(status: RunEndStatus) -> Event {
    Event::RunEnded {
        status,
        error: Some("secret path /home/zain/.ssh".to_owned()),
        reason: None,
    }
}

#[test]
fn a_finished_failed_or_waiting_run_pushes_the_chat_title_and_a_short_status() {
    let id = ConversationId::new_v7();
    let approval = Event::RunApprovalRequested {
        approval_id: ApprovalId::new_v7(),
        tool_name: "Bash".to_owned(),
        summary: "rm -rf build".to_owned(),
    };
    let question = Event::RunQuestionAsked {
        question_id: QuestionId::new_v7(),
        questions: Vec::new(),
    };
    let unknown = Event::RunDispatchUnknown {
        reason: "timeout".to_owned(),
    };
    let body = |event: &Event| push_notice(id, event, &chat("Fix flaky queue")).map(|n| n.body);

    assert_eq!(
        push_notice(
            id,
            &ended(RunEndStatus::Completed),
            &chat("Fix flaky queue")
        ),
        Some(PushNotice {
            conversation_id: id,
            title: "Fix flaky queue".to_owned(),
            body: "Finished".to_owned(),
            tag: format!("zenro:{id}"),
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
        &chat("t"),
    )
    .unwrap();

    assert!(!notice.body.contains("ssh") && !notice.title.contains("ssh"));
}

#[test]
fn stopping_a_run_yourself_or_streaming_text_never_pushes() {
    let id = ConversationId::new_v7();
    let text = Event::RunText {
        block_id: BlockId("b".to_owned()),
        text: "hi".to_owned(),
    };

    assert_eq!(
        push_notice(id, &ended(RunEndStatus::Interrupted), &chat("t")),
        None
    );
    assert_eq!(push_notice(id, &text, &chat("t")), None);
}

#[test]
fn an_archived_chat_never_pushes() {
    let archived = ChatFacts {
        title: "t".to_owned(),
        archived: true,
    };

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
fn long_titles_are_clipped_and_blank_ones_fall_back_to_a_label() {
    let id = ConversationId::new_v7();
    let event = ended(RunEndStatus::Completed);
    let long = push_notice(id, &event, &chat(&"é".repeat(300))).unwrap();
    let blank = push_notice(id, &event, &chat("  ")).unwrap();

    assert_eq!(long.title.chars().count(), TITLE_CHARS);
    assert!(long.title.ends_with('…'));
    assert_eq!(blank.title, "Chat");
}

#[test]
fn one_topic_per_chat_collapses_pending_pushes_and_only_finished_is_not_urgent() {
    let id = ConversationId::new_v7();
    let finished = push_notice(id, &ended(RunEndStatus::Completed), &chat("t")).unwrap();
    let failed = push_notice(id, &ended(RunEndStatus::Failed), &chat("t")).unwrap();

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

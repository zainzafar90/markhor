use markhor_contract::adapter::{
    AdapterEvent, ApprovalAnswer, ApprovalDecision, QuestionAnswer, TurnEndStatus,
};
use markhor_contract::question::AnswerItem;

use std::time::Duration;

use markhor_adapter_pi::Timeouts;

use crate::fake_pi::{collect, ended, fake, fast_timeouts, group_gone, wait_for};

#[tokio::test]
async fn a_dialog_pi_timed_out_lets_the_watchdog_run_again() {
    let fake = fake("stubborn", "expiring-dialog.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(1500),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(matches!(events[1], AdapterEvent::ApprovalRequested { .. }));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 1.5s".into()),
        }
    );
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn extension_confirms_and_selects_reach_markhor_and_get_answers() {
    let fake = fake("turn", "dialog-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    let approval = wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::ApprovalRequested { .. })
    })
    .await;

    assert_eq!(
        approval,
        AdapterEvent::ApprovalRequested {
            native_id: "c1".into(),
            tool_name: "pi extension".into(),
            summary: "Allow bash?\nrm -rf build".into(),
            can_allow_session: false,
            origin: None,
        }
    );

    let decision = ApprovalDecision {
        native_id: "c1".into(),
        answer: ApprovalAnswer::Allow,
    };

    handle.decisions.send(decision).await.unwrap();

    let AdapterEvent::QuestionAsked {
        native_id,
        questions,
    } = wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::QuestionAsked { .. })
    })
    .await
    else {
        unreachable!();
    };

    assert_eq!(questions[0].question, "Which?");

    let answer = QuestionAnswer {
        native_id: native_id.clone(),
        answers: vec![AnswerItem {
            question_id: native_id,
            labels: vec!["B".into()],
            other: None,
        }],
        skipped: false,
    };

    handle.answers.send(answer).await.unwrap();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );

    let replies: Vec<_> = fake
        .sent()
        .into_iter()
        .filter(|line| line["type"] == "extension_ui_response")
        .collect();

    assert_eq!(replies[0]["confirmed"], true);
    assert_eq!(replies[1]["value"], "B");
    assert_eq!(replies.len(), 2, "notify needs no reply");
}

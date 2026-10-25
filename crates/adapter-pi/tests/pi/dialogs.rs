use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus};
use zenro_contract::question::AnswerItem;

use crate::fake_pi::{collect, ended, fake, fast_timeouts, wait_for};

#[tokio::test]
async fn extension_confirms_and_selects_reach_zenro_and_get_answers() {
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
        }
    );

    let decision = ApprovalDecision {
        native_id: "c1".into(),
        allow: true,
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

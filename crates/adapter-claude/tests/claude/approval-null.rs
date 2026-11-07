use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision};
use serde_json::json;

use crate::approval::{completed, controls, response, tool_result};
use crate::fake_claude::{collect, ended, fake, fast_timeouts, next_event};

#[tokio::test]
async fn approval_preserves_null_arguments_because_null_can_clear_a_field() {
    let fake = fake("approve", "approval-null.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    loop {
        match next_event(&mut handle).await {
            Some(AdapterEvent::ApprovalRequested { .. }) => break,
            Some(_) => {}
            None => panic!("approval never arrived"),
        }
    }

    handle
        .decisions
        .send(ApprovalDecision {
            native_id: "req-1".into(),
            answer: ApprovalAnswer::Allow,
        })
        .await
        .unwrap();

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events), &completed());
    assert!(events.contains(&tool_result(false, "ran")));
    assert_eq!(
        controls(&fake),
        [response(
            "req-1",
            json!({
                "behavior": "allow",
                "updatedInput": {
                    "nickname": null,
                    "nested": { "clear": null },
                    "items": [null, { "clear": null }],
                    "text": "cut \u{fffd}",
                },
            }),
        )]
    );
}

#[tokio::test]
async fn question_defaults_accept_nulls_without_changing_the_input_echoed_with_answers() {
    let fake = fake("approve", "question-null.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let AdapterEvent::QuestionAsked { questions, .. } =
        crate::question::wait_for_question(&mut handle).await
    else {
        panic!("question card missing");
    };

    assert!(!questions[0].multi_select);
    assert_eq!(questions[0].options[0].description, "");

    crate::question::reply(
        &handle,
        vec![markhor_contract::question::AnswerItem {
            question_id: "q1".into(),
            labels: vec!["A".into()],
            other: None,
        }],
        false,
    )
    .await;

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events), &completed());
    assert_eq!(
        controls(&fake),
        [response(
            "req-q",
            json!({
                "behavior": "allow", "updatedInput": {
                    "questions": [{ "question": "Pick?", "header": "Choice",
                        "options": [{ "label": "A", "description": null }], "multiSelect": null }],
                    "extra": null, "answers": { "Pick?": "A" },
                },
            })
        )]
    );
}

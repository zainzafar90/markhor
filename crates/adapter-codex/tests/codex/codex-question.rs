use markhor_contract::adapter::{AdapterEvent, QuestionAnswer, TurnEndStatus, TurnHandle};
use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionOption};
use serde_json::json;

use crate::fake_codex::{collect, ended, fake, fast_timeouts, next_event};

pub(crate) const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

pub(crate) async fn wait_for_question(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::QuestionAsked { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before any question"),
        }
    }
}

pub(crate) async fn reply(handle: &TurnHandle, answers: Vec<AnswerItem>, skipped: bool) {
    let answer = QuestionAnswer {
        native_id: "102".into(),
        answers,
        skipped,
    };

    handle.answers.send(answer).await.unwrap();
}

pub(crate) fn picked() -> Vec<AnswerItem> {
    vec![
        AnswerItem {
            question_id: "q1".into(),
            labels: vec!["Rust".into()],
            other: None,
        },
        AnswerItem {
            question_id: "q2".into(),
            labels: vec![],
            other: Some("markhor".into()),
        },
    ]
}

fn option(label: &str, description: &str) -> QuestionOption {
    QuestionOption {
        label: label.into(),
        description: description.into(),
    }
}

#[tokio::test]
async fn schema_questions_become_a_card_and_answers_reply_in_its_shape() {
    let fake = fake("turn", "question.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    assert_eq!(
        wait_for_question(&mut handle).await,
        AdapterEvent::QuestionAsked {
            native_id: "102".into(),
            questions: vec![
                AgentQuestion {
                    id: "q1".into(),
                    header: "Pick".into(),
                    question: "Which one?".into(),
                    options: vec![option("Rust", "fast"), option("Go", "simple")],
                    multi_select: false,
                    allow_other: true,
                },
                AgentQuestion {
                    id: "q2".into(),
                    header: "Name".into(),
                    question: "What should it be called?".into(),
                    options: vec![],
                    multi_select: false,
                    allow_other: true,
                },
            ],
        }
    );

    reply(&handle, picked(), false).await;

    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({
            "id": 102,
            "result": { "answers": {
                "q1": { "answers": ["Rust"] },
                "q2": { "answers": ["markhor"] },
            } }
        })
    );
    assert_eq!(events, [COMPLETED]);
}

#[tokio::test]
async fn a_skip_replies_with_the_skip_error() {
    let fake = fake("turn", "question.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_question(&mut handle).await;
    reply(&handle, vec![], true).await;

    assert_eq!(*ended(&collect(&mut handle).await), COMPLETED);
    assert_eq!(
        fake.sent()[4],
        json!({ "id": 102, "error": { "code": -32000, "message": "Skipped in Markhor" } })
    );
}

#[tokio::test]
async fn off_schema_questions_are_declined_as_a_failed_tool_result() {
    let fake = fake("turn", "question-invalid.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({ "id": 102, "error": { "code": -32000, "message": "Markhor can't answer questions yet" } })
    );
    assert!(matches!(
        &events[2],
        AdapterEvent::ToolCall { tool_id, name, .. } if tool_id == "ask-1" && name == "requestUserInput"
    ));
    assert_eq!(
        events[3],
        AdapterEvent::ToolResult {
            tool_id: "ask-1".into(),
            is_error: true,
            output: "Markhor can't answer questions yet".into(),
        }
    );
    assert_eq!(*ended(&events), COMPLETED);
}

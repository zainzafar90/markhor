use std::time::Duration;

use serde_json::json;
use zenro_adapter_codex::Timeouts;
use zenro_contract::adapter::{AdapterEvent, QuestionAnswer, TurnEndStatus, TurnHandle};
use zenro_contract::question::{AgentQuestion, AnswerItem, QuestionOption};

use crate::fake_codex::{collect, ended, fake, fast_timeouts, next_event};

const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

async fn wait_for_question(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::QuestionAsked { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before any question"),
        }
    }
}

async fn reply(handle: &TurnHandle, answers: Vec<AnswerItem>, skipped: bool) {
    let answer = QuestionAnswer {
        native_id: "102".into(),
        answers,
        skipped,
    };

    handle.answers.send(answer).await.unwrap();
}

fn picked() -> Vec<AnswerItem> {
    vec![
        AnswerItem {
            question_id: "q1".into(),
            labels: vec!["Rust".into()],
            other: None,
        },
        AnswerItem {
            question_id: "q2".into(),
            labels: vec![],
            other: Some("zenro".into()),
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
                "q2": { "answers": ["zenro"] },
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
        json!({ "id": 102, "error": { "code": -32000, "message": "Skipped in Zenro" } })
    );
}

#[tokio::test]
async fn off_schema_questions_are_declined_as_a_failed_tool_result() {
    let fake = fake("turn", "question-invalid.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({ "id": 102, "error": { "code": -32000, "message": "Zenro can't answer questions yet" } })
    );
    assert!(matches!(
        &events[1],
        AdapterEvent::ToolCall { tool_id, name, .. } if tool_id == "ask-1" && name == "requestUserInput"
    ));
    assert_eq!(
        events[2],
        AdapterEvent::ToolResult {
            tool_id: "ask-1".into(),
            is_error: true,
            output: "Zenro can't answer questions yet".into(),
        }
    );
    assert_eq!(*ended(&events), COMPLETED);
}

#[tokio::test]
async fn the_watchdog_waits_while_a_question_is_pending() {
    let fake = fake("turn", "question.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(800),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_question(&mut handle).await;
    tokio::time::sleep(Duration::from_millis(2000)).await;
    reply(&handle, picked(), false).await;

    assert_eq!(*ended(&collect(&mut handle).await), COMPLETED);
}

#[tokio::test]
async fn a_resolved_question_lets_the_watchdog_run_again() {
    let fake = fake("turn", "question-resolved.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(800),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_question(&mut handle).await;

    assert_eq!(
        *ended(&collect(&mut handle).await),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 800ms".into()),
        }
    );
}

#[tokio::test]
async fn interrupt_skips_a_pending_question_then_interrupts() {
    let fake = fake("turn", "question-interrupt.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_question(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;
    let sent = fake.sent();

    assert_eq!(
        sent[4],
        json!({ "id": 102, "error": { "code": -32000, "message": "Skipped in Zenro" } })
    );
    assert_eq!(sent[5]["method"], "turn/interrupt");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
}

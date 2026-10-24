use std::time::Duration;

use serde_json::{Value, json};
use zenro_adapter_claude::Timeouts;
use zenro_contract::adapter::{AdapterEvent, QuestionAnswer, TurnEndStatus, TurnHandle};
use zenro_contract::question::{AgentQuestion, AnswerItem, QuestionOption};

use crate::approval::{completed, controls, deny, response, tool_result};
use crate::fake_claude::{collect, ended, fake, fast_timeouts, next_event};

async fn wait_for_question(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::QuestionAsked { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before QuestionAsked"),
        }
    }
}

fn item(question_id: &str, labels: &[&str], other: Option<&str>) -> AnswerItem {
    AnswerItem {
        question_id: question_id.into(),
        labels: labels.iter().map(|label| (*label).into()).collect(),
        other: other.map(str::to_owned),
    }
}

fn question(
    id: &str,
    header: &str,
    text: &str,
    options: &[(&str, &str)],
    multi: bool,
) -> AgentQuestion {
    AgentQuestion {
        id: id.into(),
        header: header.into(),
        question: text.into(),
        options: options
            .iter()
            .map(|(label, description)| QuestionOption {
                label: (*label).into(),
                description: (*description).into(),
            })
            .collect(),
        multi_select: multi,
        allow_other: true,
    }
}

async fn reply(handle: &TurnHandle, answers: Vec<AnswerItem>, skipped: bool) {
    let answer = QuestionAnswer {
        native_id: "req-q".into(),
        answers,
        skipped,
    };

    handle.answers.send(answer).await.unwrap();
}

fn asked_input() -> Value {
    let frames =
        std::fs::read_to_string(crate::fake_claude::fixtures().join("frames/question-ask.jsonl"))
            .unwrap();
    let request: Value = serde_json::from_str(frames.lines().nth(1).unwrap()).unwrap();

    request["request"]["input"].clone()
}

#[tokio::test]
async fn a_question_request_becomes_a_card_in_order() {
    let fake = fake("approve", "question-ask.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    assert_eq!(
        wait_for_question(&mut handle).await,
        AdapterEvent::QuestionAsked {
            native_id: "req-q".into(),
            questions: vec![
                question(
                    "q1",
                    "Database",
                    "Which database?",
                    &[("SQLite", "One file"), ("Postgres", "A server")],
                    false,
                ),
                question(
                    "q2",
                    "Checks",
                    "Which checks?",
                    &[("fmt", "Format"), ("clippy", "Lint"), ("test", "Tests")],
                    true,
                ),
                question(
                    "q3",
                    "Name",
                    "Name it?",
                    &[("zenro", "The default"), ("zen", "Short")],
                    false,
                ),
            ],
        }
    );
}

#[tokio::test]
async fn answers_go_back_keyed_by_question_text() {
    let fake = fake("approve", "question-ask.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_question(&mut handle).await;
    reply(
        &handle,
        vec![
            item("q1", &["Postgres"], None),
            item("q2", &["fmt", "test"], Some("bench")),
            item("q3", &[], Some("zenro-x")),
        ],
        false,
    )
    .await;

    let events = collect(&mut handle).await;

    let mut input = asked_input();
    input["answers"] = json!({
        "Which database?": "Postgres",
        "Which checks?": "fmt, test, bench",
        "Name it?": "zenro-x",
    });

    assert!(events.contains(&tool_result(false, "ran")), "{events:?}");
    assert_eq!(*ended(&events), completed());
    assert_eq!(
        controls(&fake),
        [response(
            "req-q",
            json!({ "behavior": "allow", "updatedInput": input })
        )]
    );
}

#[tokio::test]
async fn skip_tells_claude_it_was_skipped_in_zenro() {
    let fake = fake("approve", "question-ask.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_question(&mut handle).await;
    reply(&handle, Vec::new(), true).await;

    let events = collect(&mut handle).await;

    assert!(events.contains(&tool_result(true, "denied")), "{events:?}");
    assert_eq!(*ended(&events), completed());
    assert_eq!(controls(&fake), [deny("req-q", "Skipped in Zenro")]);
}

#[tokio::test]
async fn unparseable_questions_are_denied_at_once_without_a_card() {
    let fake = fake("approve", "question-unparseable.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    let events = collect(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::QuestionAsked { .. })),
        "{events:?}"
    );
    assert_eq!(*ended(&events), completed());
    assert_eq!(
        controls(&fake),
        [deny("req-q", "Zenro can't answer questions yet")]
    );
}

#[tokio::test]
async fn the_silence_watchdog_waits_while_a_question_is_pending() {
    let fake = fake("approve", "question-ask.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(200),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_question(&mut handle).await;
    tokio::time::sleep(timeouts.silence * 5).await;
    reply(&handle, Vec::new(), true).await;

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
}

#[tokio::test]
async fn interrupt_while_a_question_is_pending_denies_then_interrupts() {
    let fake = fake("approve-wait", "question-ask.jsonl");
    let request = fake.request(false, None);
    let interrupt_id = format!("zenro-interrupt-{}", request.run_id);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    wait_for_question(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        controls(&fake),
        [
            deny("req-q", "Denied in Zenro"),
            json!({
                "type": "control_request",
                "request_id": interrupt_id,
                "request": { "subtype": "interrupt" },
            }),
        ]
    );
}

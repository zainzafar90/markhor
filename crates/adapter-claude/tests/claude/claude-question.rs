use markhor_contract::adapter::{AdapterEvent, QuestionAnswer, TurnHandle};
use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionOption};
use serde_json::{Value, json};

use crate::approval::{completed, controls, deny, response, tool_result};
use crate::fake_claude::{collect, ended, fake, fast_timeouts, next_event};

pub(crate) async fn wait_for_question(handle: &mut TurnHandle) -> AdapterEvent {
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

pub(crate) async fn reply(handle: &TurnHandle, answers: Vec<AnswerItem>, skipped: bool) {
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
                    &[("markhor", "The default"), ("zen", "Short")],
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
            item("q3", &[], Some("markhor-x")),
        ],
        false,
    )
    .await;

    let events = collect(&mut handle).await;

    let mut input = asked_input();

    input["answers"] = json!({
        "Which database?": "Postgres",
        "Which checks?": "fmt, test, bench",
        "Name it?": "markhor-x",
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
async fn skip_tells_claude_it_was_skipped_in_markhor() {
    let fake = fake("approve", "question-ask.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_question(&mut handle).await;
    reply(&handle, Vec::new(), true).await;

    let events = collect(&mut handle).await;

    assert!(events.contains(&tool_result(true, "denied")), "{events:?}");
    assert_eq!(*ended(&events), completed());
    assert_eq!(controls(&fake), [deny("req-q", "Skipped in Markhor")]);
}

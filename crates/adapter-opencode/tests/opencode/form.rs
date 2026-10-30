use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, QuestionAnswer, TurnHandle};
use markhor_contract::question::AnswerItem;
use serde_json::{Value, json};
use tokio::sync::mpsc::error::TryRecvError;

use crate::approval::{assert_completed, calls_eventually};
use crate::fake_opencode::{FakeOpenCode, collect, fake, fast_timeouts, next_event};

pub const REPLY: &str = "/api/session/ses_fake1/form/frm_1/reply";
pub const SKIP: &str = "/api/session/ses_fake1/form/frm_1?message=Skipped%20in%20Markhor";

pub async fn wait_for_question(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::QuestionAsked { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before any question"),
        }
    }
}

pub fn questions(events: &[AdapterEvent]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::QuestionAsked { .. }))
        .count()
}

fn item(question: &str, labels: &[&str], other: Option<&str>) -> AnswerItem {
    AnswerItem {
        question_id: question.to_owned(),
        labels: labels.iter().map(|label| (*label).to_owned()).collect(),
        other: other.map(str::to_owned),
    }
}

pub async fn answer(handle: &TurnHandle, skipped: bool) {
    let answers = if skipped {
        Vec::new()
    } else {
        vec![
            item("db", &["Postgres"], None),
            item("langs", &["Rust", "TS"], None),
            item("name", &[], Some("markhor")),
        ]
    };

    let answer = QuestionAnswer {
        native_id: "frm_1".into(),
        answers,
        skipped,
    };

    handle.answers.send(answer).await.unwrap();
}

pub fn reply_bodies(fake: &FakeOpenCode) -> Vec<Value> {
    fake.calls("POST", REPLY)
        .into_iter()
        .map(|call| call["body"].clone())
        .collect()
}

#[tokio::test]
async fn form_fields_become_questions_and_answers_are_submitted() {
    let fake = fake("form-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    let AdapterEvent::QuestionAsked {
        native_id,
        questions,
    } = wait_for_question(&mut handle).await
    else {
        unreachable!()
    };
    let shapes: Vec<_> = questions
        .iter()
        .map(|q| {
            (
                q.id.as_str(),
                q.options.len(),
                q.multi_select,
                q.allow_other,
            )
        })
        .collect();

    assert_eq!(native_id, "frm_1");
    assert_eq!(
        shapes,
        [
            ("db", 2, false, true),
            ("langs", 2, true, false),
            ("name", 0, false, true)
        ]
    );
    assert_eq!(questions[0].question, "Which one?");

    answer(&handle, false).await;
    assert_completed(&collect(&mut handle).await);

    assert_eq!(
        reply_bodies(&fake),
        [json!({"answer": {"db": "pg", "langs": ["rs", "ts"], "name": "markhor"}})]
    );
    assert!(fake.calls("DELETE", SKIP).is_empty());
}

#[tokio::test]
async fn a_skipped_form_is_cancelled_with_a_message() {
    let fake = fake("form-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_question(&mut handle).await;
    answer(&handle, true).await;
    assert_completed(&collect(&mut handle).await);

    assert_eq!(calls_eventually(&fake, "DELETE", SKIP, 1).await.len(), 1);
    assert!(fake.calls("DELETE", SKIP)[0]["body"].is_null());
    assert!(reply_bodies(&fake).is_empty());
}

#[tokio::test]
async fn the_watchdog_waits_while_a_form_is_pending() {
    let fake = fake("form-turn");
    let silence = Duration::from_secs(1);

    let (_adapter, mut handle) = fake.start(
        markhor_adapter_opencode::Timeouts {
            silence,
            ..fast_timeouts()
        },
        fake.request(),
    );

    wait_for_question(&mut handle).await;
    tokio::time::sleep(silence * 3).await;

    assert!(matches!(handle.events.try_recv(), Err(TryRecvError::Empty)));

    answer(&handle, false).await;
    assert_completed(&collect(&mut handle).await);
}

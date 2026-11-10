use markhor_contract::adapter::{AdapterEvent, QuestionAnswer};
use markhor_contract::question::AnswerItem;
use serde_json::{Value, json};

use crate::dialog::{Dialog, Pending, classify};

fn asked(body: Value) -> (Pending, AdapterEvent) {
    match classify(&body) {
        Dialog::Ask { pending, event } => (pending, *event),
        _ => panic!("not a question or approval"),
    }
}

fn answer(labels: &[&str], other: Option<&str>, skipped: bool) -> QuestionAnswer {
    QuestionAnswer {
        native_id: "d".into(),
        answers: vec![AnswerItem {
            question_id: "d".into(),
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            other: other.map(str::to_owned),
        }],
        skipped,
    }
}

fn line(text: String) -> Value {
    serde_json::from_str(&text).unwrap()
}

#[test]
fn the_markhor_guard_is_answered_in_house() {
    let body = json!({
        "type": "extension_ui_request", "id": "g", "method": "input",
        "title": "markhor.reference-write", "placeholder": "../refs/a.rs",
    });

    assert!(matches!(classify(&body), Dialog::Guard { path, .. } if path == "../refs/a.rs"));
}

#[test]
fn confirms_become_approvals() {
    let (pending, event) = asked(json!({
        "id": "d", "method": "confirm", "title": "Allow bash?", "message": "rm -rf build",
    }));

    assert_eq!(
        event,
        AdapterEvent::ApprovalRequested {
            native_id: "d".into(),
            tool_name: "pi extension".into(),
            summary: "Allow bash?\nrm -rf build".into(),
            can_allow_session: false,
            origin: None,
        }
    );
    assert_eq!(line(pending.decision_line(true))["confirmed"], true);
    assert_eq!(line(pending.refusal_line())["cancelled"], true);
}

#[test]
fn selects_answer_only_with_an_offered_option() {
    let (pending, event) = asked(json!({
        "id": "d", "method": "select", "title": "Pick", "options": ["A", "B"],
    }));

    let AdapterEvent::QuestionAsked { questions, .. } = event else {
        panic!("not a question");
    };

    assert_eq!(questions[0].options.len(), 2);
    assert!(!questions[0].allow_other);
    assert_eq!(
        line(pending.answer_line(&answer(&["B"], None, false)))["value"],
        "B"
    );
    assert_eq!(
        line(pending.answer_line(&answer(&["C"], None, false)))["cancelled"],
        true
    );
    assert_eq!(
        line(pending.answer_line(&answer(&["A"], None, true)))["cancelled"],
        true
    );
}

#[test]
fn text_dialogs_take_free_text() {
    let (pending, event) = asked(json!({ "id": "d", "method": "editor", "title": "Edit" }));

    let AdapterEvent::QuestionAsked { questions, .. } = event else {
        panic!("not a question");
    };

    assert!(questions[0].allow_other);
    assert_eq!(
        line(pending.answer_line(&answer(&[], Some("hi"), false)))["value"],
        "hi"
    );
    assert!(matches!(
        classify(&json!({ "id": "n", "method": "notify" })),
        Dialog::Ignore
    ));
}

#[test]
fn a_zero_timeout_never_expires_and_fractions_still_do() {
    let dialog = |timeout: Value| {
        asked(json!({ "id": "d", "method": "confirm", "title": "Go?", "timeout": timeout })).0
    };

    assert!(dialog(json!(0)).expires.is_none());
    assert!(dialog(json!(1.5)).expires.is_some());
    assert!(dialog(json!(-1)).expires.is_some());
}

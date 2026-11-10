use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

use super::*;
use crate::normalize::Step;
use crate::wire::parse_frame;

fn feed(normalizer: &mut Normalizer, kind: &str, data: Value) -> Step {
    let frame = parse_frame(&json!({ "type": kind, "data": data })).unwrap();

    normalizer.frame(frame)
}

fn ask(session: &str, id: &str) -> Value {
    json!({"id": id, "sessionID": session, "action": "bash",
           "resources": ["rm -rf /tmp/x"], "metadata": {"command": "rm -rf /tmp/x"}})
}

#[test]
fn permissions_surface_once_for_own_and_child_sessions() {
    let mut normalizer = Normalizer::new("ses_a");

    feed(
        &mut normalizer,
        "session.created",
        json!({"sessionID": "ses_child", "parentID": "ses_a"}),
    );

    let foreign = feed(&mut normalizer, "permission.asked", ask("ses_b", "per_b"));
    let child = feed(
        &mut normalizer,
        "permission.asked",
        ask("ses_child", "per_c"),
    );
    let again = feed(
        &mut normalizer,
        "permission.asked",
        ask("ses_child", "per_c"),
    );

    assert!(foreign.ask.is_none() && foreign.events.is_empty());
    assert_eq!(
        child.ask,
        Some(Ask::Permission {
            session: "ses_child".into(),
            id: "per_c".into(),
        })
    );
    assert_eq!(
        child.events,
        vec![AdapterEvent::ApprovalRequested {
            native_id: "per_c".into(),
            tool_name: "bash".into(),
            summary: "rm -rf /tmp/x\n{\"command\":\"rm -rf /tmp/x\"}".into(),
            can_allow_session: false,
            origin: None,
        }]
    );
    assert!(again.ask.is_none() && again.events.is_empty());
}

#[test]
fn unsafe_permission_ids_are_never_surfaced() {
    let mut normalizer = Normalizer::new("ses_a");

    let step = feed(
        &mut normalizer,
        "permission.asked",
        ask("ses_a", "per_../x"),
    );

    assert!(step.ask.is_none() && step.events.is_empty());
}

#[test]
fn questions_and_replies_become_asks_without_events() {
    let mut normalizer = Normalizer::new("ses_a");

    let question = feed(
        &mut normalizer,
        "question.asked",
        json!({"id": "que_1", "sessionID": "ses_a"}),
    );
    let replied = feed(
        &mut normalizer,
        "permission.replied",
        json!({"sessionID": "ses_a", "requestID": "per_1", "reply": "once"}),
    );

    assert!(question.events.is_empty());
    assert_eq!(
        question.ask,
        Some(Ask::Question {
            session: "ses_a".into(),
            id: "que_1".into(),
        })
    );
    assert_eq!(replied.ask, Some(Ask::Settled { id: "per_1".into() }));
}

fn form(session: &str, id: &str, kind: &str) -> Value {
    json!({"form": {"id": id, "sessionID": session, "title": "Pick",
                    "fields": [{"type": kind, "key": "k", "options": [{"value": "a", "label": "A"}]}]}})
}

#[test]
fn forms_surface_once_and_unmappable_forms_are_cancelled() {
    let mut normalizer = Normalizer::new("ses_a");

    let foreign = feed(
        &mut normalizer,
        "form.created",
        form("ses_b", "frm_b", "string"),
    );
    let first = feed(
        &mut normalizer,
        "form.created",
        form("ses_a", "frm_1", "string"),
    );
    let again = feed(
        &mut normalizer,
        "form.created",
        form("ses_a", "frm_1", "string"),
    );
    let boolean = feed(
        &mut normalizer,
        "form.created",
        form("ses_a", "frm_2", "boolean"),
    );

    assert!(foreign.ask.is_none() && foreign.events.is_empty());
    assert!(matches!(first.ask, Some(Ask::Form { ref id, .. }) if id == "frm_1"));
    assert!(matches!(
        first.events.as_slice(),
        [AdapterEvent::QuestionAsked { native_id, questions }]
            if native_id == "frm_1" && questions.len() == 1
    ));
    assert!(again.ask.is_none() && again.events.is_empty());
    assert!(boolean.events.is_empty());
    assert_eq!(
        boolean.ask,
        Some(Ask::Question {
            session: "ses_a".into(),
            id: "frm_2".into(),
        })
    );
}

#[test]
fn summaries_are_clipped_on_a_char_boundary() {
    let asked = Asked {
        id: "per_1".into(),
        action: String::new(),
        tool: None,
        resources: vec!["é".repeat(MAX_SUMMARY)],
        metadata: Value::Null,
    };

    let text = summary(&asked);

    assert!(text.len() <= MAX_SUMMARY);
    assert!(text.ends_with('…'));
}

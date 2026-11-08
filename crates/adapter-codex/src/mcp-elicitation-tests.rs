#![allow(clippy::unwrap_used)]

use markhor_contract::adapter::ApprovalAnswer;
use serde_json::{Value, json};

use super::{answerable, reply};
use crate::approval::{Request, classify, reply_for};

fn recorded() -> Value {
    serde_json::from_str(include_str!("../tests/fixtures/t3/mcp-elicitation.json")).unwrap()
}

fn with_schema(properties: Value, required: Value) -> Value {
    let mut params = recorded();

    params["requestedSchema"] = json!({
        "type": "object", "properties": properties, "required": required,
    });

    params
}

#[test]
fn allow_picks_the_once_option_never_a_lasting_one() {
    assert_eq!(
        reply(&recorded(), ApprovalAnswer::Allow),
        json!({ "action": "accept", "content": { "approval": "once" } })
    );
    assert_eq!(
        reply(&recorded(), ApprovalAnswer::AllowSession),
        reply(&recorded(), ApprovalAnswer::Allow)
    );
}

#[test]
fn deny_declines() {
    assert_eq!(
        reply(&recorded(), ApprovalAnswer::Deny),
        json!({ "action": "decline" })
    );
}

#[test]
fn a_required_field_we_cannot_fill_is_declined() {
    let email = with_schema(json!({ "email": { "type": "string" } }), json!(["email"]));

    assert_eq!(
        reply(&email, ApprovalAnswer::Allow),
        json!({ "action": "decline" })
    );
    assert!(!answerable(&email));
}

#[test]
fn defaults_and_a_persistence_boolean_are_filled_without_persisting() {
    let params = with_schema(
        json!({
            "remember": { "type": "boolean", "title": "Always allow this" },
            "mode": { "type": "string", "default": "fast" },
        }),
        json!(["remember", "mode"]),
    );

    assert_eq!(
        reply(&params, ApprovalAnswer::Allow),
        json!({ "action": "accept", "content": { "remember": false, "mode": "fast" } })
    );
}

#[test]
fn a_lasting_default_is_never_sent() {
    let params = with_schema(
        json!({ "approval": { "type": "string", "enum": ["session", "always"], "default": "always" } }),
        json!(["approval"]),
    );

    assert_eq!(
        reply(&params, ApprovalAnswer::Allow),
        json!({ "action": "decline" })
    );
}

#[test]
fn a_url_elicitation_is_never_approved() {
    let params = json!({ "mode": "url", "message": "Sign in", "serverName": "x", "url": "u" });

    assert_eq!(
        reply(&params, ApprovalAnswer::Allow),
        json!({ "action": "decline" })
    );
    assert!(!answerable(&params));
}

#[test]
fn a_recorded_form_becomes_an_approval_card_and_answers_the_request() {
    let Request::Approval(tool) = classify(&json!(8), "mcpServer/elicitation/request", &recorded())
    else {
        panic!("not an approval");
    };

    assert_eq!(tool.name, "mcpServerElicitation");
    assert_eq!(
        reply_for(&json!(8), &tool, ApprovalAnswer::Allow),
        r#"{"id":8,"result":{"action":"accept","content":{"approval":"once"}}}"#
    );
    assert_eq!(
        reply_for(&json!(8), &tool, ApprovalAnswer::Deny),
        r#"{"id":8,"result":{"action":"decline"}}"#
    );
}

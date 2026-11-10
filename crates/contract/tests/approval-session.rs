#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::block::Block;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::turn_input::ApprovalAnswer;
use markhor_contract::write::Decision;

#[test]
fn allow_session_decision_uses_snake_case() {
    let text = serde_json::to_string(&Decision::AllowSession).unwrap();

    assert_eq!(text, "\"allow_session\"");
    assert_eq!(
        serde_json::from_str::<Decision>(&text).unwrap(),
        Decision::AllowSession
    );
}

#[test]
fn allowed_session_status_uses_snake_case() {
    let text = serde_json::to_string(&ApprovalStatus::AllowedSession).unwrap();

    assert_eq!(text, "\"allowed_session\"");
}

#[test]
fn approval_block_without_the_flag_decodes_as_false() {
    let old = r#"{"block_id":"apr:01920000-0000-7000-8000-00000000d001","ordinal":7,
        "command_id":"01920000-0000-7000-8000-00000000a001",
        "run_id":"01920000-0000-7000-8000-00000000b001","kind":"approval",
        "approval_id":"01920000-0000-7000-8000-00000000d001","tool_name":"Bash",
        "summary":"ls","status":"pending"}"#;
    let block: Block = serde_json::from_str(old).unwrap();
    let text = serde_json::to_string(&block).unwrap();

    assert!(text.contains("\"can_allow_session\":false"));
}

#[test]
fn only_deny_does_not_allow() {
    assert!(ApprovalAnswer::Allow.allows());
    assert!(ApprovalAnswer::AllowSession.allows());
    assert!(!ApprovalAnswer::Deny.allows());
}

#[test]
fn approval_origin_is_optional_and_round_trips() {
    let head = r#"{"block_id":"apr:01920000-0000-7000-8000-00000000d001","ordinal":7,
        "command_id":"01920000-0000-7000-8000-00000000a001",
        "run_id":"01920000-0000-7000-8000-00000000b001","kind":"approval",
        "approval_id":"01920000-0000-7000-8000-00000000d001","tool_name":"Bash",
        "summary":"ls","status":"pending""#;
    let bare: Block = serde_json::from_str(&format!("{head}}}")).unwrap();
    let named: Block = serde_json::from_str(&format!(r#"{head},"origin":"Find tests"}}"#)).unwrap();

    assert!(!serde_json::to_string(&bare).unwrap().contains("origin"));
    assert!(
        serde_json::to_string(&named)
            .unwrap()
            .contains(r#""origin":"Find tests""#)
    );
}

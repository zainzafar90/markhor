use super::*;

fn request(subtype: &str, tool_name: &str) -> ControlRequest {
    serde_json::from_value(serde_json::json!({
        "request_id": "r1",
        "request": { "subtype": subtype, "tool_name": tool_name, "input": { "command": "ls" } },
    }))
    .unwrap()
}

fn decision(native_id: &str, allow: bool) -> ApprovalDecision {
    let answer = if allow {
        ApprovalAnswer::Allow
    } else {
        ApprovalAnswer::Deny
    };

    ApprovalDecision {
        native_id: native_id.to_owned(),
        answer,
    }
}

fn suggested() -> ControlRequest {
    serde_json::from_value(serde_json::json!({
        "request_id": "r2",
        "request": {
            "subtype": "can_use_tool", "tool_name": "Bash", "input": { "command": "ls" },
            "permission_suggestions": [{ "type": "addRules", "destination": "localSettings" }],
        },
    }))
    .unwrap()
}

#[test]
fn suggestions_make_the_request_rememberable() {
    let mut approvals = Approvals::default();

    let plain = approvals.on_request(request("can_use_tool", "Bash"));
    let rich = approvals.on_request(suggested());

    assert!(matches!(
        plain,
        Reaction::Ask(AdapterEvent::ApprovalRequested {
            can_allow_session: false,
            ..
        })
    ));
    assert!(matches!(
        rich,
        Reaction::Ask(AdapterEvent::ApprovalRequested {
            can_allow_session: true,
            ..
        })
    ));
}

#[test]
fn allow_session_answers_with_the_suggestions() {
    let mut approvals = Approvals::default();

    approvals.on_request(suggested());

    let answer = ApprovalDecision {
        native_id: "r2".to_owned(),
        answer: ApprovalAnswer::AllowSession,
    };
    let line = approvals.decide(answer).unwrap();

    assert!(line.contains("updatedPermissions"));
    assert!(line.contains(r#""destination":"session""#));
}

#[test]
fn allow_session_without_suggestions_is_a_plain_allow() {
    let mut approvals = Approvals::default();

    approvals.on_request(request("can_use_tool", "Bash"));

    let answer = ApprovalDecision {
        native_id: "r1".to_owned(),
        answer: ApprovalAnswer::AllowSession,
    };

    assert!(
        !approvals
            .decide(answer)
            .unwrap()
            .contains("updatedPermissions")
    );
}

#[test]
fn a_tool_request_waits_until_decided_once() {
    let mut approvals = Approvals::default();

    assert!(matches!(
        approvals.on_request(request("can_use_tool", "Bash")),
        Reaction::Ask(AdapterEvent::ApprovalRequested { .. })
    ));
    assert!(approvals.is_pending());
    assert!(approvals.decide(decision("other", true)).is_none());
    assert!(approvals.decide(decision("r1", true)).is_some());
    assert!(approvals.decide(decision("r1", false)).is_none());
    assert!(!approvals.is_pending());
}

#[test]
fn unparseable_questions_are_refused_without_waiting() {
    let mut approvals = Approvals::default();

    let ask = approvals.on_request(request("can_use_tool", "AskUserQuestion"));
    let other = approvals.on_request(request("elicitation", ""));

    assert!(matches!(ask, Reaction::Reply(line) if line.contains(NO_QUESTIONS)));
    assert!(matches!(other, Reaction::Reply(line) if line.contains(r#""subtype":"error""#)));
    assert!(!approvals.is_pending());
}

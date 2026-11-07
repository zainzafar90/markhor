use super::*;

#[test]
fn command_approvals_carry_their_item() {
    let params = json!({ "itemId": "c1", "command": "rm -rf /tmp/x", "threadId": "th" });

    let Request::Approval(tool) =
        classify(&json!(9), "item/commandExecution/requestApproval", &params)
    else {
        panic!("not an approval");
    };

    assert_eq!(tool.id, "c1");
    assert_eq!(tool.name, "commandExecution");
}

#[test]
fn decisions_map_to_accept_and_decline() {
    assert_eq!(
        decision_line(&json!(9), ApprovalAnswer::Allow),
        r#"{"id":9,"result":{"decision":"accept"}}"#
    );
    assert_eq!(
        decision_line(&json!(9), ApprovalAnswer::AllowSession),
        r#"{"id":9,"result":{"decision":"acceptForSession"}}"#
    );
    assert_eq!(
        decision_line(&json!("a"), ApprovalAnswer::Deny),
        r#"{"id":"a","result":{"decision":"decline"}}"#
    );
}

#[test]
fn off_schema_questions_are_declined_with_a_message() {
    let params = json!({ "itemId": "q1", "questions": [], "isBlocking": true });

    let Request::Question { reply, tool } =
        classify(&json!(5), "item/tool/requestUserInput", &params)
    else {
        panic!("not a question");
    };

    assert!(reply.contains(QUESTION_OUTPUT), "{reply}");
    assert_eq!(tool.id, "q1");
}

#[test]
fn elicitations_are_declined() {
    let params = json!({ "serverName": "linear", "message": "Pick one" });

    let Request::Question { reply, tool } =
        classify(&json!(6), "mcpServer/elicitation/request", &params)
    else {
        panic!("not a question");
    };

    assert_eq!(reply, r#"{"id":6,"result":{"action":"decline"}}"#);
    assert_eq!(tool.id, "elicitation-6");
}

#[test]
fn other_requests_get_a_method_error() {
    let Request::Refuse(reply) = classify(&json!("q"), "attestation/generate", &json!({})) else {
        panic!("not refused");
    };

    assert!(reply.contains(r#""code":-32601"#));
}

#[test]
fn permission_requests_grant_the_request_or_nothing() {
    let params = json!({
        "itemId": "perm-1",
        "cwd": "/w",
        "permissions": { "network": { "enabled": true } }
    });
    let Request::Approval(tool) = classify(&json!(4), "item/permissions/requestApproval", &params)
    else {
        panic!("expected an approval");
    };

    assert!(
        reply_for(&json!(4), &tool, ApprovalAnswer::Allow)
            .contains(r#""permissions":{"network":{"enabled":true}}"#)
    );
    assert!(reply_for(&json!(4), &tool, ApprovalAnswer::Deny).contains(r#""permissions":{}"#));
    assert!(
        reply_for(&json!(4), &tool, ApprovalAnswer::AllowSession).contains(r#""scope":"turn""#)
    );
    assert!(!can_allow_session(&tool));
}

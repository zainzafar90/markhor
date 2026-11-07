use super::*;
use markhor_contract::run_end::EndReason;
use serde_json::json;

use crate::failure::Failure;

fn frame(kind: &str, data: Value) -> Option<Frame> {
    parse_frame(&json!({"id": "evt_1", "type": kind, "data": data}))
}

#[test]
fn frames_without_a_session_are_dropped() {
    assert_eq!(frame("server.heartbeat", json!({})), None);
    assert_eq!(parse_frame(&json!({"type": "x"})), None);
}

#[test]
fn tool_frames_key_by_message_and_call() {
    let called = frame(
        "session.tool.called",
        json!({"sessionID": "ses_1", "assistantMessageID": "msg_a", "id": "call_1", "input": {"path": "/x"}}),
    );

    assert_eq!(
        called.unwrap().event,
        BusEvent::ToolCalled {
            tool: "msg_a:call_1".into(),
            input: r#"{"path":"/x"}"#.into(),
        }
    );
}

#[test]
fn permission_keeps_its_source_tool() {
    let asked = frame(
        "permission.asked",
        json!({"id": "per_1", "sessionID": "ses_1", "action": "external_directory",
               "resources": ["/tmp/*"], "source": {"type": "tool", "messageID": "msg_a", "id": "call_1"}}),
    );

    assert_eq!(
        asked.unwrap().event,
        BusEvent::Permission(Asked {
            id: "per_1".into(),
            action: "external_directory".into(),
            tool: Some("msg_a:call_1".into()),
            resources: vec!["/tmp/*".into()],
            metadata: Value::Null,
        })
    );
}

#[test]
fn questions_and_forms_parse_with_their_ids() {
    let question = frame(
        "question.asked",
        json!({"id": "que_1", "sessionID": "ses_1"}),
    );
    let form = frame(
        "form.created",
        json!({"form": {"id": "frm_1", "sessionID": "ses_1", "title": "Pick", "fields": []}}),
    );
    let replied = frame(
        "permission.replied",
        json!({"sessionID": "ses_1", "requestID": "per_1", "reply": "once"}),
    );

    assert_eq!(
        question.unwrap().event,
        BusEvent::Question { id: "que_1".into() }
    );
    assert_eq!(
        form.unwrap().event,
        BusEvent::Form {
            id: "frm_1".into(),
            title: "Pick".into(),
            fields: json!([]),
        }
    );
    assert_eq!(
        replied.unwrap().event,
        BusEvent::PermissionSettled { id: "per_1".into() }
    );
}

#[test]
fn failed_execution_carries_the_error() {
    let failed = frame(
        "session.execution.failed",
        json!({"sessionID": "ses_1", "error": {"type": "provider.auth", "message": ""}}),
    );

    assert_eq!(
        failed.unwrap().event,
        BusEvent::ExecutionEnded(Native::Failed(Failure {
            text: Some("provider.auth".into()),
            reason: Some(EndReason::SignedOut),
        }))
    );
}

/* shape from opencode 2.2.1 progress event */
#[test]
fn shell_progress_names_the_shell_for_its_tool() {
    let progress = frame(
        "session.tool.progress",
        json!({"sessionID": "ses_1", "assistantMessageID": "msg_a", "id": "call_1",
               "metadata": {"shellID": "sh_1b6368104001O16LPdT1ONLT8P"}}),
    );

    assert_eq!(
        progress.unwrap().event,
        BusEvent::ToolShell {
            tool: "msg_a:call_1".into(),
            shell: "sh_1b6368104001O16LPdT1ONLT8P".into(),
        }
    );
}

#[test]
fn progress_without_a_shell_is_ignored() {
    let progress = frame(
        "session.tool.progress",
        json!({"sessionID": "ses_1", "assistantMessageID": "msg_a", "id": "call_1", "metadata": {}}),
    );

    assert_eq!(progress.unwrap().event, BusEvent::Ignored);
}

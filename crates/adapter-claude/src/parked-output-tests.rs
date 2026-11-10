use markhor_contract::subagent_update::SubagentStatus;

use super::observe_parked;
use crate::agent_process::Carry;
use crate::log_capture::logged;

#[test]
fn parked_output_is_logged_by_id_without_its_content() {
    let mut carry = Carry::default();
    let logged = logged(|| {
        for frame in [
            r#"{"type":"assistant","uuid":"wake-uuid","message":{"id":"wake-message","content":[{"type":"tool_use","id":"read-1","name":"Read","input":{"file_path":"output"}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"read-1","content":"finished"}]}}"#,
            r#"{"type":"assistant","uuid":"reply-uuid","message":{"id":"reply-message","content":[{"type":"text","text":"done"}]}}"#,
            r#"{"type":"result","subtype":"success"}"#,
        ] {
            observe_parked(&mut carry, frame);
        }
    });

    for expected in [
        "wake-uuid",
        "wake-message",
        "Read",
        "read-1",
        "reply-message",
    ] {
        assert!(logged.contains(expected), "lost {expected}: {logged}");
    }

    for secret in ["file_path", "finished", "done"] {
        assert!(!logged.contains(secret), "logged {secret}: {logged}");
    }

    assert!(!carry.wake_open);
}

#[test]
fn a_parked_task_frame_is_told_as_a_child_update() {
    let mut carry = Carry::default();
    let frame = r#"{"type":"system","subtype":"task_notification","task_id":"a1","tool_use_id":"toolu_1","status":"completed","summary":"CHILD_DONE"}"#;
    let seen = observe_parked(&mut carry, frame);
    let [update] = seen.subagents.as_slice() else {
        panic!("no update: {seen:?}");
    };

    assert_eq!(update.tool_id, "toolu_1");
    assert_eq!(update.status, SubagentStatus::Completed);
    assert_eq!(update.summary.as_deref(), Some("CHILD_DONE"));
}

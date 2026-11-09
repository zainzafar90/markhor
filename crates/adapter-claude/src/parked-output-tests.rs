use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use markhor_contract::subagent_update::SubagentStatus;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use super::observe_parked;
use crate::agent_process::Carry;

struct Capture(Arc<Mutex<String>>);

struct Fields(String);

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.push_str(&format!("{}={value:?} ", field.name()));
    }
}

impl Subscriber for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = Fields(String::new());

        event.record(&mut fields);
        self.0.lock().unwrap().push_str(&fields.0);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

#[test]
fn parked_output_is_logged_by_id_without_its_content() {
    let log = Arc::new(Mutex::new(String::new()));
    let mut carry = Carry::default();

    tracing::subscriber::with_default(Capture(log.clone()), || {
        for frame in [
            r#"{"type":"assistant","uuid":"wake-uuid","message":{"id":"wake-message","content":[{"type":"tool_use","id":"read-1","name":"Read","input":{"file_path":"output"}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"read-1","content":"finished"}]}}"#,
            r#"{"type":"assistant","uuid":"reply-uuid","message":{"id":"reply-message","content":[{"type":"text","text":"done"}]}}"#,
            r#"{"type":"result","subtype":"success"}"#,
        ] {
            observe_parked(&mut carry, frame);
        }
    });

    let logged = log.lock().unwrap();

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

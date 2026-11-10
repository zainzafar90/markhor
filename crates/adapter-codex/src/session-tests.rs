use crate::ending::TurnEnd;
use crate::rpc_error::RpcError;
use crate::session::*;
use crate::wire::{THREAD_ID, TURN_ID};
use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::ids::RunId;
use serde_json::Value;
use serde_json::json;

fn session(resume: bool) -> Session {
    Session::new(request(resume))
}

fn request(resume: bool) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: markhor_contract::ids::ConversationId::new_v7(),
        keep_warm: false,
        cut: None,
        spawn: Default::default(),
        cwd: "/".into(),
        text: "hi".into(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId("0190f0a0-0000-7000-8000-000000000001".into()),
        resume,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
    }
}

#[test]
fn a_warm_session_skips_the_handshake_and_compacts_on_its_live_thread() {
    let mut compact = request(true);

    compact.text = "/compact".into();

    let thread = LiveThread {
        id: "live".into(),
        model: None,
        reported_model: "gpt-5".into(),
        holds_mode: false,
    };
    let Advance::StartTurn { started, line } = Session::warm(compact, thread).opening() else {
        panic!("a warm session must start its turn at once");
    };
    let line: Value = serde_json::from_str(&line).unwrap();

    assert_eq!(
        started,
        vec![AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId("live".into()),
            model: "gpt-5".into(),
        }]
    );
    assert_eq!(line["id"], TURN_ID);
    assert_eq!(line["method"], "thread/compact/start");
    assert_eq!(line["params"], json!({ "threadId": "live" }));
}

#[test]
fn a_fresh_thread_reports_the_id_codex_picked() {
    let mut session = session(false);
    let result = json!({ "thread": { "id": "codex-own" }, "model": "gpt-5" });

    let Advance::StartTurn { started, .. } = session.response(Some(THREAD_ID), Ok(result)) else {
        panic!("turn not started");
    };

    assert_eq!(
        started,
        vec![AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId("codex-own".into()),
            model: "gpt-5".into(),
        }]
    );
}

#[test]
fn handshake_errors_and_foreign_resumes_are_rejected() {
    let mut resumed = session(true);
    let foreign = json!({ "thread": { "id": "someone-else" } });

    let mismatch = resumed.response(Some(THREAD_ID), Ok(foreign));
    let refused = resumed.response(
        Some(THREAD_ID),
        Err(RpcError::new(None, "permission denied")),
    );

    assert!(matches!(mismatch, Advance::Reject(end) if end.error.is_some()));
    assert_eq!(
        refused,
        Advance::Reject(TurnEnd::failed(
            "codex thread/resume failed: permission denied"
        ))
    );
}

#[test]
fn interrupt_needs_both_ids() {
    let mut session = session(false);

    assert!(session.interrupt_line().is_none());

    session.response(Some(THREAD_ID), Ok(json!({ "thread": { "id": "th" } })));
    session.response(Some(TURN_ID), Ok(json!({ "turn": { "id": "tu" } })));

    let line: Value = serde_json::from_str(&session.interrupt_line().unwrap()).unwrap();

    assert_eq!(line["method"], "turn/interrupt");
    assert_eq!(line["params"], json!({ "threadId": "th", "turnId": "tu" }));
}

fn methods(advance: Advance) -> Vec<Value> {
    match advance {
        Advance::OpenThread(lines) => lines
            .iter()
            .map(|line| serde_json::from_str::<Value>(line).unwrap()["method"].clone())
            .collect(),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_default_resume_with_no_default_anywhere_fails_instead_of_keeping_the_old_model() {
    let mut resumed = session(true);
    let opened = resumed.response(Some(1), Ok(json!({})));
    let unset = resumed.response(Some(5), Ok(json!({ "config": { "model": null } })));
    let empty = resumed.response(Some(6), Ok(json!({ "data": [], "nextCursor": null })));

    assert_eq!(
        methods(opened),
        [json!("initialized"), json!("config/read")]
    );
    assert_eq!(methods(unset), [json!("model/list")]);
    assert_eq!(
        empty,
        Advance::Reject(TurnEnd::failed(
            "codex model/list named no default to reset to"
        ))
    );
}

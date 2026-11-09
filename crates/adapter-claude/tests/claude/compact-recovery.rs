use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::reconcile::reconcile_as;

#[tokio::test]
async fn a_compaction_before_dispatch_cannot_prove_the_new_command_ran() {
    let verdict = reconcile_as(Some("compacted.jsonl"), |session| ReconcileRequest {
        started: false,
        steers: Vec::new(),
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(session.to_owned()),
        cwd: "/tmp/work".to_owned(),
        prompt: COMPACT_COMMAND.to_owned(),
        dispatched_at: "2026-10-24T10:00:08.000Z".to_owned(),
        resume: true,
        shown_text: String::new(),
        config_dir: None,
        transcript_boundary: None,
    })
    .await;

    assert!(matches!(verdict, Reconciled::Unknown { .. }));
}

#[tokio::test]
async fn an_automatic_boundary_cannot_complete_an_unsent_compact_command() {
    let verdict = reconcile_as(Some("compact-automatic.jsonl"), |session| {
        ReconcileRequest {
            started: false,
            steers: Vec::new(),
            run_id: RunId::new_v7(),
            native_session_id: NativeSessionId(session.to_owned()),
            cwd: "/tmp/work".to_owned(),
            prompt: COMPACT_COMMAND.to_owned(),
            dispatched_at: "2026-10-24T10:00:00.000Z".to_owned(),
            resume: true,
            shown_text: String::new(),
            config_dir: None,
            transcript_boundary: None,
        }
    })
    .await;

    assert!(matches!(verdict, Reconciled::Unknown { .. }));
}

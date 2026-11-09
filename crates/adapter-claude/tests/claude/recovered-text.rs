use markhor_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::reconcile::{reconcile_as, request};

#[tokio::test]
async fn recovery_returns_only_the_text_the_chat_lacks() {
    let verdict = reconcile_as(Some("completed.jsonl"), |session| ReconcileRequest {
        started: false,
        steers: Vec::new(),
        shown_text: "Let me look. ".to_owned(),
        config_dir: None,
        transcript_boundary: None,
        ..request(session, true)
    })
    .await;

    assert_eq!(
        verdict,
        Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text: Some("Hello there!".to_owned()),
        }
    );
}

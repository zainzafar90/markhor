use std::time::Duration;

use markhor_adapter_opencode::prompt_message_id;
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake, fake_with, fast_timeouts, text_of};

#[tokio::test]
async fn the_prompt_carries_an_ascending_id_derived_from_its_run() {
    let fake = fake("text-turn");
    let request = fake.request();
    let run_id = request.run_id;

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let id = prompt_message_id(run_id);
    let sent = &fake.calls("POST", "/api/session/ses_fake1/prompt")[0]["body"];
    let millis = u64::from_str_radix(&run_id.0.simple().to_string()[..12], 16).unwrap();
    let stamp = (millis * 0x1000 + 1) & 0xFFFF_FFFF_FFFF;

    assert_eq!(sent["id"], id);
    assert_eq!(
        id,
        prompt_message_id(run_id),
        "the same run mints the same id"
    );
    assert_eq!(&id[..16], format!("msg_{stamp:012x}"));
    assert_eq!(id.len(), 30);
    assert!(id[16..].chars().all(|c| c.is_ascii_alphanumeric()));
}

#[tokio::test]
async fn reconcile_finds_the_turn_by_its_minted_id_when_the_text_differs() {
    let run_id = RunId::new_v7();
    let minted = prompt_message_id(run_id);
    let fake = fake_with("history-minted", json!({ "fill": { "minted": minted } }));
    let request = ReconcileRequest {
        started: false,
        steers: Vec::new(),
        run_id,
        native_session_id: NativeSessionId("ses_existing1".to_owned()),
        cwd: fake.cwd.display().to_string(),
        prompt: "Say hello".to_owned(),
        dispatched_at: "2026-10-24T12:00:00.000Z".to_owned(),
        resume: true,
        shown_text: String::new(),
        config_dir: None,
        transcript_boundary: None,
    };
    let adapter = fake.adapter(fast_timeouts());
    let receiver = adapter.reconcile(request).unwrap();
    let verdict = tokio::time::timeout(Duration::from_secs(20), receiver)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        verdict,
        Reconciled::Completed {
            evidence: "OpenCode finished the turn".to_owned(),
            text: Some("Hello".to_owned()),
        }
    );
}

#[tokio::test]
async fn a_server_error_after_opencode_stored_the_prompt_keeps_the_turn() {
    let fake = fake_with("stored-prompt-turn", json!({ "prompt_failure": "taken" }));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Hello there!");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_server_error_for_a_prompt_opencode_never_stored_fails_the_turn() {
    let fake = fake_with("stored-prompt-turn", json!({ "prompt_failure": "lost" }));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_lost_prompt_reply_still_recovers_the_turn_from_the_minted_id() {
    let fake = fake_with("drop-turn", json!({"prompt_reply_delay": 7}));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Hello world");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

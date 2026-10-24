//! T06/T07 at the store layer over real SQLite files and connections.

mod support;

use std::sync::{Arc, Barrier};
use std::thread;

use support::*;
use zenro_intake::{CommandKind, IntakeError, Store, Submission};

fn race(
    store: &Store,
    submissions: Vec<(&'static str, Submission)>,
) -> Vec<Result<zenro_intake::Accepted, IntakeError>> {
    let barrier = Arc::new(Barrier::new(submissions.len()));
    let handles: Vec<_> = submissions
        .into_iter()
        .map(|(device, sub)| {
            let (store, barrier) = (store.clone(), barrier.clone());
            thread::spawn(move || {
                barrier.wait();
                store.accept(CONV, device, &sub)
            })
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

#[test]
fn concurrent_identical_submissions_commit_one_command_and_share_receipt() {
    let (_dir, store) = temp_store();
    let sub = Submission::queue_next("cmd-same", "run the tests");
    let results = race(&store, (0..16).map(|_| ("mac", sub.clone())).collect());

    let accepted: Vec<_> = results.into_iter().map(Result::unwrap).collect();
    assert_eq!(
        accepted.iter().filter(|a| !a.replayed).count(),
        1,
        "exactly one first commit"
    );
    assert!(
        accepted.iter().all(|a| a.receipt == accepted[0].receipt),
        "one frozen receipt"
    );
    assert_eq!(counts(&store), (1, 1, 1));
    assert_eq!(store.conversation_revision(CONV).unwrap(), 1);
}

#[test]
fn retry_after_lost_acknowledgement_returns_original_receipt() {
    let (_dir, store) = temp_store();
    let mut first = Submission::queue_next("cmd-lost", "hello");
    first.expected_conversation_revision = Some(0);
    first.client_timestamp = Some("2026-10-23T10:00:00Z".into());
    let original = store.accept(CONV, "mac", &first).unwrap(); // reply "lost"

    // Another append advances the conversation before the retry arrives.
    store
        .accept(CONV, "phone", &Submission::queue_next("cmd-other", "x"))
        .unwrap();

    // Retry carries different transport/observation metadata only.
    let mut retry = first.clone();
    retry.expected_conversation_revision = Some(2);
    retry.client_timestamp = Some("2026-10-23T10:05:00Z".into());
    let replay = store.accept(CONV, "mac", &retry).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.receipt, original.receipt);
    assert_eq!(store.command("cmd-lost").unwrap().receipt, original.receipt);
    assert_eq!(counts(&store), (2, 2, 2));
}

#[test]
fn changed_payload_under_same_id_conflicts_and_preserves_original() {
    let (_dir, store) = temp_store();
    let original = store
        .accept(CONV, "mac", &Submission::queue_next("cmd-1", "original"))
        .unwrap();

    let changed_text = Submission::queue_next("cmd-1", "different");
    let mut changed_model = Submission::queue_next("cmd-1", "original");
    changed_model.settings.model = Some("model-z".into());
    let mut changed_policy = Submission::queue_next("cmd-1", "original");
    changed_policy.settings.permission_policy_ref = Some("policy:strict".into());
    let trailing_space = Submission::queue_next("cmd-1", "original ");

    // A control kind reusing an accepted ID is a changed intent, not merely
    // an unsupported request: identity resolves first.
    let mut as_steer = Submission::queue_next("cmd-1", "original");
    as_steer.kind = CommandKind::Steer;
    as_steer.expected_run_id = Some("run-1".into());
    let mut as_interrupt = Submission::queue_next("cmd-1", "original");
    as_interrupt.kind = CommandKind::Interrupt;

    for sub in [
        &changed_text,
        &changed_model,
        &changed_policy,
        &trailing_space,
        &as_steer,
        &as_interrupt,
    ] {
        assert_eq!(store.accept(CONV, "mac", sub), Err(IntakeError::IdConflict));
    }
    let same = Submission::queue_next("cmd-1", "original");
    assert_eq!(
        store.accept(OTHER_CONV, "mac", &same),
        Err(IntakeError::IdConflict),
        "other conversation"
    );

    assert_eq!(store.command("cmd-1").unwrap().receipt, original.receipt);
    let text: String = raw(&store)
        .query_row(
            "SELECT submitted_text FROM commands WHERE command_id = 'cmd-1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(text, "original");
    assert_eq!(counts(&store), (1, 1, 1));
}

#[test]
fn identical_retry_from_another_owner_device_returns_first_receipt() {
    // Command IDs are environment-local for one owner; the authenticated
    // device is origin metadata, not part of the submitted intent.
    let (_dir, store) = temp_store();
    let sub = Submission::queue_next("cmd-1", "original");
    let first = store.accept(CONV, "mac", &sub).unwrap();
    let from_phone = store.accept(CONV, "phone", &sub).unwrap();
    assert!(from_phone.replayed);
    assert_eq!(from_phone.receipt, first.receipt);
    assert_eq!(
        from_phone.receipt.origin_device, "mac",
        "first origin preserved"
    );
    assert_eq!(counts(&store), (1, 1, 1));
}

#[test]
fn explicit_override_equal_to_default_is_a_different_intent() {
    // Fingerprints cover what was submitted, not what it resolved to.
    let (_dir, store) = temp_store();
    store
        .accept(CONV, "mac", &Submission::queue_next("cmd-1", "hi"))
        .unwrap();
    let mut explicit = Submission::queue_next("cmd-1", "hi");
    explicit.settings.model = Some("model-a".into());
    assert_eq!(
        store.accept(CONV, "mac", &explicit),
        Err(IntakeError::IdConflict)
    );
}

#[test]
fn client_payload_hash_must_match_server_fingerprint() {
    let (_dir, store) = temp_store();
    let mut sub = Submission::queue_next("cmd-h", "hash me");
    sub.payload_hash = Some("00".repeat(32));
    assert!(matches!(
        store.accept(CONV, "mac", &sub),
        Err(IntakeError::Invalid(_))
    ));
    sub.payload_hash = Some(sub.fingerprint(CONV));
    let accepted = store.accept(CONV, "mac", &sub).unwrap();
    assert_eq!(accepted.receipt.fingerprint, sub.fingerprint(CONV));
}

#[test]
fn receipts_and_journal_are_immutable_inside_sqlite() {
    let (_dir, store) = temp_store();
    store
        .accept(CONV, "mac", &Submission::queue_next("cmd-1", "hi"))
        .unwrap();
    let conn = raw(&store);
    for sql in [
        "UPDATE commands SET snap_model = 'other'",
        "DELETE FROM commands",
        "UPDATE events SET payload = '{}'",
        "DELETE FROM events",
    ] {
        let err = conn.execute(sql, []).unwrap_err().to_string();
        assert!(
            err.contains("immutable") || err.contains("append-only"),
            "{sql}: {err}"
        );
    }
    // Mutable status is separate and may change without touching the receipt.
    conn.execute("UPDATE queue_items SET status = 'cancelled'", [])
        .unwrap();
    let cmd = store.command("cmd-1").unwrap();
    assert_eq!(
        (cmd.status.as_str(), cmd.receipt.acceptance_state.as_str()),
        ("cancelled", "accepted")
    );
}

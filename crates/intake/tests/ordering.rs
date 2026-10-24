//! T08 (intake only), frozen snapshots, restart durability and unsupported
//! controls over real SQLite. Persistence failures: persistence_failure.rs.

mod support;

use std::sync::{Arc, Barrier};
use std::thread;

use support::*;
use zenro_intake::{IntakeError, Store, Submission};

#[test]
fn mac_and_phone_appends_from_same_observed_revision_are_both_ordered() {
    for _round in 0..10 {
        let (_dir, store) = temp_store();
        let barrier = Arc::new(Barrier::new(2));
        let handles: Vec<_> = [("mac", "cmd-mac"), ("phone", "cmd-phone")]
            .into_iter()
            .map(|(device, id)| {
                let (store, barrier) = (store.clone(), barrier.clone());
                thread::spawn(move || {
                    // Both observed revision 0 and type the same text: still two intents.
                    let mut sub = Submission::queue_next(id, "continue");
                    sub.expected_conversation_revision = Some(0);
                    barrier.wait();
                    store.accept(CONV, device, &sub).unwrap()
                })
            })
            .collect();
        let mut accepted: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        accepted.sort_by_key(|a| a.receipt.queue_position);

        let r: Vec<_> = accepted.iter().map(|a| &a.receipt).collect();
        assert_eq!((r[0].queue_position, r[1].queue_position), (1, 2));
        assert_eq!((r[0].resulting_revision, r[1].resulting_revision), (1, 2));
        assert!(
            r[0].event_seq < r[1].event_seq,
            "journal order matches server queue order"
        );
        assert_ne!(r[0].command_id, r[1].command_id);
        assert!(accepted.iter().all(|a| !a.replayed && a.status == "queued"));
        assert_eq!(counts(&store), (2, 2, 2));
        let view = store.queue_view(CONV).unwrap();
        assert_eq!(
            view.entries
                .iter()
                .map(|e| e.command_id.as_str())
                .collect::<Vec<_>>(),
            vec![r[0].command_id.as_str(), r[1].command_id.as_str()]
        );
    }
}

#[test]
fn accepted_snapshot_survives_default_changes_and_restart() {
    let (dir, store) = temp_store();
    let a = store
        .accept(CONV, "mac", &Submission::queue_next("cmd-a", "first"))
        .unwrap();
    assert_eq!(
        (
            a.receipt.snapshot.model.as_str(),
            a.receipt.snapshot.settings_revision
        ),
        ("model-a", 1)
    );

    assert_eq!(
        store
            .update_defaults(CONV, 1, &defaults("model-b"))
            .unwrap(),
        2
    );
    // Settings are a conditional mutation: a stale observer conflicts.
    assert_eq!(
        store.update_defaults(CONV, 1, &defaults("model-c")),
        Err(IntakeError::RevisionConflict { current: 2 })
    );

    let retry = store
        .accept(CONV, "mac", &Submission::queue_next("cmd-a", "first"))
        .unwrap();
    assert_eq!(
        retry.receipt, a.receipt,
        "retry after default change keeps original snapshot"
    );

    drop(store);
    let reopened = Store::open(&dir.path().join("intake.sqlite3"), ENV).unwrap();
    let after_restart = reopened
        .accept(CONV, "mac", &Submission::queue_next("cmd-a", "first"))
        .unwrap();
    assert!(after_restart.replayed);
    assert_eq!(after_restart.receipt, a.receipt);

    let b = reopened
        .accept(CONV, "mac", &Submission::queue_next("cmd-b", "second"))
        .unwrap();
    assert_eq!(
        (
            b.receipt.snapshot.model.as_str(),
            b.receipt.snapshot.settings_revision
        ),
        ("model-b", 2)
    );
    let mut c = Submission::queue_next("cmd-c", "third");
    c.settings.model = Some("model-explicit".into());
    let c = reopened.accept(CONV, "mac", &c).unwrap();
    assert_eq!(c.receipt.snapshot.model, "model-explicit");
    assert_eq!(c.receipt.snapshot.permission_policy_ref, "policy:default");
    assert_eq!(reopened.receipts(CONV).unwrap().len(), 3);
}

#[test]
fn reopening_with_another_environment_id_is_refused() {
    let (dir, store) = temp_store();
    drop(store);
    let err = Store::open(&dir.path().join("intake.sqlite3"), "env-other").unwrap_err();
    assert!(matches!(err, IntakeError::Invalid(_)));
}

#[test]
fn steer_and_interrupt_are_rejected_and_never_enqueued() {
    let (_dir, store) = temp_store();
    for kind in [
        zenro_intake::CommandKind::Steer,
        zenro_intake::CommandKind::Interrupt,
    ] {
        let mut sub = Submission::queue_next("cmd-ctl", "change course");
        sub.kind = kind;
        sub.expected_run_id = Some("run-1".into());
        assert!(matches!(
            store.accept(CONV, "mac", &sub),
            Err(IntakeError::Unsupported(_))
        ));
    }
    assert_eq!(counts(&store), (0, 0, 0));
    // Rejection is not durable: the ID was never bound, so a queue-next may use it.
    let ok = store
        .accept(
            CONV,
            "mac",
            &Submission::queue_next("cmd-ctl", "change course"),
        )
        .unwrap();
    assert!(!ok.replayed);
}

#[test]
fn revision_the_server_never_reached_requires_resync() {
    let (_dir, store) = temp_store();
    let mut sub = Submission::queue_next("cmd-f", "from the future");
    sub.expected_conversation_revision = Some(5);
    assert_eq!(
        store.accept(CONV, "mac", &sub),
        Err(IntakeError::ResyncRequired { current: 0 })
    );
    assert_eq!(
        store.accept("conv-missing", "mac", &Submission::queue_next("cmd-m", "x")),
        Err(IntakeError::UnknownConversation)
    );
    assert_eq!(counts(&store), (0, 0, 0));
}

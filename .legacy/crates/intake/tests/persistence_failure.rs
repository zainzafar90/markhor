//! Scoped T45 at the store layer: an acceptance that does not commit is
//! never acknowledged and leaves no trace. Two distinct failure points:
//! a statement abort mid-transaction, and a real failing COMMIT.
//! Disk-full and running-provider behavior are out of scope here.

mod support;

use support::faults::*;
use support::*;
use zenro_intake::{IntakeError, Store, Submission};

fn seeded() -> (tempfile::TempDir, Store, Vec<(i64, String, String)>) {
    let (dir, store) = temp_store();
    store
        .accept(CONV, "mac", &Submission::queue_next("cmd-0", "before"))
        .unwrap();
    let journal = journal(&store);
    (dir, store, journal)
}

fn assert_fresh_retry(store: &Store, sub: &Submission, before: &[(i64, String, String)]) {
    let ok = store.accept(CONV, "mac", sub).unwrap();
    assert!(!ok.replayed, "nothing from the failed attempt was retained");
    assert_eq!(
        (ok.receipt.queue_position, ok.receipt.resulting_revision),
        (2, 2)
    );
    assert_eq!(
        ok.receipt.event_seq,
        before.last().unwrap().0 + 1,
        "no journal gap"
    );
    assert_eq!(counts(store), (2, 2, 2));
}

#[test]
fn aborted_statement_mid_transaction_is_not_acknowledged_and_rolls_back() {
    let (_dir, store, before) = seeded();
    let state = durable_state(&store);
    abort_queue_insert_statement(&store);

    let sub = Submission::queue_next("cmd-1", "during failure");
    assert!(matches!(
        store.accept(CONV, "mac", &sub),
        Err(IntakeError::Persistence(_))
    ));
    assert_eq!(durable_state(&store), state);
    assert_eq!(store.command("cmd-1"), Err(IntakeError::UnknownCommand));

    clear_statement_abort(&store);
    assert_fresh_retry(&store, &sub, &before);
}

#[test]
fn failing_commit_is_not_acknowledged_and_leaves_no_trace() {
    let (_dir, store, before) = seeded();
    let state = durable_state(&store);
    let view = store.queue_view(CONV).unwrap();
    fail_at_commit(&store);

    // Every production statement runs; only COMMIT fails (deferred FK).
    let sub = Submission::queue_next("cmd-1", "during commit failure");
    let err = store.accept(CONV, "mac", &sub).unwrap_err();
    assert!(
        matches!(err, IntakeError::Persistence(ref m) if m.contains("FOREIGN KEY")),
        "{err:?}"
    );
    assert_eq!(
        durable_state(&store),
        state,
        "commands/queue/events/revision/projection unchanged"
    );
    assert_eq!(journal(&store), before);
    assert_eq!(store.conversation_revision(CONV).unwrap(), 1);
    assert_eq!(store.queue_view(CONV).unwrap(), view);
    assert_eq!(store.command("cmd-1"), Err(IntakeError::UnknownCommand));

    clear_commit_failure(&store);
    assert_fresh_retry(&store, &sub, &before);
}

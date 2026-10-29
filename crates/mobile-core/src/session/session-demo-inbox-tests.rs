use super::session_demo_kit::{card_titled, demo};
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::session::session_clock::now_ms;

#[tokio::test]
async fn the_demo_inbox_has_one_of_each_state_in_triage_order() {
    let session = demo().await;
    let snapshot = session.lock().snapshot(now_ms());
    let titles: Vec<_> = snapshot
        .cards
        .iter()
        .map(|card| card.title.as_str())
        .collect();
    let statuses: Vec<_> = snapshot.cards.iter().map(|card| card.status).collect();

    assert_eq!(snapshot.connection, ConnectionState::Connected);
    assert!(!snapshot.updating);
    assert_eq!(
        statuses,
        [
            CardStatus::NeedsYou,
            CardStatus::NeedsYou,
            CardStatus::NeedsYou,
            CardStatus::Failed,
            CardStatus::Working,
            CardStatus::Done,
        ]
    );
    assert_eq!(titles[0], "Pick a test runner");
    assert_eq!(snapshot.shelf.len(), 1);
    assert_eq!(snapshot.shelf[0].title, "Old spike on caching");
}

#[tokio::test]
async fn cards_carry_steps_failure_reason_changes_and_project() {
    let session = demo().await;
    let working = card_titled(&session, "Fix the flaky sync test");
    let failed = card_titled(&session, "Migrate the billing job");
    let done = card_titled(&session, "Tidy the README");

    assert_eq!((working.steps_done, working.steps_total), (2, 4));
    assert_eq!(
        failed.fail_reason.as_deref(),
        Some("Agent error: the process exited with code 1")
    );
    assert_eq!(
        done.changes.map(|each| (each.added, each.removed)),
        Some((40, 12))
    );
    assert!(working.project_name.is_some());
}

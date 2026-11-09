use std::sync::{Arc, Mutex};

use super::session_demo_kit::{card_titled, cards, demo};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::session::session_clock::now_ms;

#[tokio::test]
async fn stopping_a_run_ends_it_and_a_second_stop_finds_nothing() {
    let session = demo().await;
    let card = card_titled(&session, "Fix the flaky sync test");

    session.stop_run(&card.id, None).await.unwrap();
    session.refresh_list().await.unwrap();

    assert_eq!(
        card_titled(&session, "Fix the flaky sync test").status,
        CardStatus::Stopped
    );
    assert!(matches!(
        session.stop_run(&card.id, None).await,
        Err(CoreError::NotPending)
    ));
}

#[tokio::test]
async fn shelving_and_seeing_move_chats_between_the_list_and_the_shelf() {
    let session = demo().await;
    let done = card_titled(&session, "Tidy the README");

    session.mark_seen(&done.id, None).await.unwrap();
    session.refresh_list().await.unwrap();
    assert_eq!(
        card_titled(&session, "Tidy the README").status,
        CardStatus::Idle
    );

    session
        .mark(
            &done.id,
            markhor_contract::conversation_marks::MarkChange::Snooze { until: None },
            None,
        )
        .await
        .unwrap();
    session.refresh_list().await.unwrap();
    assert!(!cards(&session).iter().any(|card| card.id == done.id));
}

#[tokio::test]
async fn unpairing_clears_everything_and_the_demo_can_pair_again() {
    let session = demo().await;
    let seen = Arc::new(Mutex::new(0));

    session.forget().unwrap();

    let snapshot = session.lock().snapshot(now_ms());

    assert_eq!(snapshot.connection, ConnectionState::Unpaired);
    assert!(snapshot.cards.is_empty() && snapshot.shelf.is_empty());
    assert!(matches!(
        session.refresh_list().await,
        Err(CoreError::Unpaired)
    ));

    session
        .claim("https://mac.tail.ts.net/#pair=abc")
        .await
        .unwrap();
    *seen.lock().unwrap() += 1;

    assert_eq!(cards(&session).len(), 6);
}

#[tokio::test]
async fn bad_ids_are_refused_before_any_request() {
    let session = demo().await;

    assert!(matches!(
        session.approval_detail("../../etc", None).await,
        Err(CoreError::Invalid { .. })
    ));
    assert!(matches!(
        session.decide_approval("nope", false, None).await,
        Err(CoreError::Invalid { .. })
    ));
}

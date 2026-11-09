use super::session_core::Session;
use super::session_demo_kit::{card_titled, demo};
use crate::ffi::ffi_error::CoreError;

fn held(session: &Session) -> String {
    session.lock().pairing.clone().unwrap().credential_id
}

#[tokio::test]
async fn a_matching_ticket_pins_the_transport_it_was_checked_against() {
    let session = demo().await;
    let ticket = held(&session);
    let pinned = session.pinned_with_ticket(Some(&ticket)).unwrap();

    assert!(session.is_current(&pinned));
}

#[tokio::test]
async fn a_ticket_of_a_replaced_pairing_pins_nothing() {
    let session = demo().await;
    let old = held(&session);

    session.enter_demo().unwrap();

    assert!(matches!(
        session.pinned_with_ticket(Some(&old)),
        Err(CoreError::Invalid { reason }) if reason.contains("replaced")
    ));
}

#[tokio::test]
async fn a_stop_from_an_old_ticket_never_reaches_the_new_server() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let old = held(&session);

    session.enter_demo().unwrap();

    assert!(matches!(
        session.stop_run(&card.id, Some(&old)).await,
        Err(CoreError::Invalid { .. })
    ));
}

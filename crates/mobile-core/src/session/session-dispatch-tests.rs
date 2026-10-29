use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use super::session_dispatch_kit::{
    APPROVAL, approval_id, confirmed, connected_to, quiet_period, server,
};
use crate::ffi::ffi_records::ConnectionState;

#[tokio::test]
async fn an_unmoved_link_lets_the_allow_through() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();
    let sent = session.send_allow(ticket, approval_id()).await;

    assert!(sent.is_some_and(|(_, result)| result.is_ok()));
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_link_that_moves_after_the_ticket_means_allow_is_never_written() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();

    session.lock().invalidate_link();

    assert!(session.send_allow(ticket, approval_id()).await.is_none());
    quiet_period().await;
    assert_eq!(
        seen.load(Ordering::SeqCst),
        0,
        "no request reached the server"
    );
}

#[tokio::test]
async fn a_disconnect_after_the_ticket_cancels_the_send_too() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();

    session.set_connection(ConnectionState::Reconnecting);

    assert!(session.send_allow(ticket, approval_id()).await.is_none());
    quiet_period().await;
    assert_eq!(seen.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_resync_while_the_request_is_in_flight_cancels_it() {
    let (origin, seen) = server(true).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();
    let racing = Arc::clone(&session);
    let send = tokio::spawn(async move { racing.send_allow(ticket, approval_id()).await });

    while seen.load(Ordering::SeqCst) == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    session.lock().invalidate_link();

    let ended = tokio::time::timeout(Duration::from_secs(2), send).await;

    assert!(ended.unwrap().unwrap().is_none());
}

#[tokio::test]
async fn a_second_ticket_needs_a_new_confirmation() {
    let (origin, _seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);
    session.allow_ticket(APPROVAL).unwrap();

    assert!(session.allow_ticket(APPROVAL).is_err());
}

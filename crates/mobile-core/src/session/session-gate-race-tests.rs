use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use super::session_dispatch_kit::{
    APPROVAL, approval_id, confirmed, connected_to, quiet_period, server,
};
use super::session_hook::Hold;

#[tokio::test]
async fn the_link_cannot_move_while_an_allow_holds_the_gate() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;
    let hold = Arc::new(Hold::default());

    confirmed(&session);
    *session.hold_after_gate.lock().unwrap() = Some(hold.clone());

    let ticket = session.allow_ticket(APPROVAL).unwrap();
    let racing = Arc::clone(&session);
    let send = tokio::spawn(async move { racing.send_allow(ticket, approval_id()).await });

    hold.reached.notified().await;

    let before = session.lock().link;

    session.lock().invalidate_link();
    quiet_period().await;

    assert_eq!(
        session.lock().link,
        before,
        "the generation waits for the gate"
    );
    assert!(session.lock().needs_bump);

    hold.proceed.notify_one();

    assert!(
        send.await.unwrap().is_none(),
        "cancel wins before the first poll"
    );
    assert_eq!(seen.load(Ordering::SeqCst), 0, "nothing was written");

    for _ in 0..50 {
        if session.lock().link == before + 1 {
            break;
        }

        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    assert_eq!(session.lock().link, before + 1);
    assert!(!session.lock().needs_bump);
}

#[tokio::test]
async fn a_send_that_reaches_the_gate_after_an_invalidation_is_refused() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();
    let writer = session.gate.write().await;

    session.lock().invalidate_link();

    let racing = Arc::clone(&session);
    let send = tokio::spawn(async move { racing.send_allow(ticket, approval_id()).await });

    quiet_period().await;
    drop(writer);

    assert!(send.await.unwrap().is_none());
    assert_eq!(seen.load(Ordering::SeqCst), 0);
}

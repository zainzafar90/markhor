use super::*;

async fn ends_soon(session: Session) -> bool {
    tokio::time::timeout(Duration::from_millis(200), session.end.ended())
        .await
        .is_ok()
}

fn signed_in(access: &SlotAccess, owner: Option<&str>, now: Instant) -> Session {
    let ticket = access.issue_ticket(grant(owner), now).unwrap();
    let cookie = access
        .redeem(&ticket, None, now)
        .unwrap()
        .unwrap()
        .cookie_value;

    access.session(&cookie, now).unwrap()
}

#[tokio::test]
async fn a_revoked_device_ends_its_open_streams_but_not_the_hosts() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let phone = signed_in(&access, Some("phone"), now);
    let host = signed_in(&access, None, now);

    access.drop_unknown(&HashSet::new());

    assert!(ends_soon(phone).await);
    assert!(!ends_soon(host).await);
}

#[tokio::test]
async fn an_expired_session_ends_its_open_streams() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let session = signed_in(&access, None, now);

    access.expire(now + secs(12 * 3600 - 1));
    assert!(!ends_soon(session.clone()).await);

    access.expire(now + secs(12 * 3600));
    assert!(ends_soon(session).await);
}

#[tokio::test]
async fn closing_the_slot_ends_every_open_stream() {
    let access = SlotAccess::default();
    let session = signed_in(&access, None, Instant::now());

    access.clear();

    assert!(ends_soon(session).await);
}

use std::collections::HashSet;

use super::*;

fn grant(owner: Option<&str>) -> Grant {
    Grant {
        owner: owner.map(str::to_owned),
        path: "/app?x=1".to_owned(),
        ui_origin: Some("http://localhost:5173".to_owned()),
    }
}

fn secs(count: u64) -> Duration {
    Duration::from_secs(count)
}

#[test]
fn a_ticket_signs_in_once_and_the_second_use_gets_nothing() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let ticket = access.issue_ticket(grant(Some("phone")), now).unwrap();
    let first = access.redeem(&ticket, None, now).unwrap();

    assert_eq!(first.unwrap().path, "/app?x=1");
    assert!(access.redeem(&ticket, None, now).unwrap().is_none());
}

#[test]
fn a_ticket_dies_after_sixty_seconds() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let ticket = access.issue_ticket(grant(None), now).unwrap();

    assert!(
        access
            .redeem(&ticket, None, now + secs(60))
            .unwrap()
            .is_none()
    );

    let fresh = access.issue_ticket(grant(None), now).unwrap();

    assert!(
        access
            .redeem(&fresh, None, now + secs(59))
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_guessed_ticket_signs_in_nobody() {
    let access = SlotAccess::default();

    access.issue_ticket(grant(None), Instant::now()).unwrap();

    assert!(
        access
            .redeem("0".repeat(32).as_str(), None, Instant::now())
            .unwrap()
            .is_none()
    );
}

#[test]
fn the_cookie_value_is_the_session_and_it_expires_after_twelve_hours() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let ticket = access.issue_ticket(grant(Some("phone")), now).unwrap();
    let cookie = access
        .redeem(&ticket, None, now)
        .unwrap()
        .unwrap()
        .cookie_value;

    assert_ne!(cookie, ticket);

    let session = access.session(&cookie, now + secs(12 * 3600 - 1));

    assert_eq!(session.unwrap().owner.as_deref(), Some("phone"));
    assert!(access.session(&cookie, now + secs(12 * 3600)).is_none());
    assert!(access.session("nope", now).is_none());
}

#[test]
fn a_ticket_is_not_a_cookie_value() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let ticket = access.issue_ticket(grant(None), now).unwrap();

    assert!(access.session(&ticket, now).is_none());
}

#[test]
fn dropping_a_device_ends_its_cookies_and_tickets_but_not_another_devices() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let phone = access.issue_ticket(grant(Some("phone")), now).unwrap();
    let tablet = access.issue_ticket(grant(Some("tablet")), now).unwrap();
    let phone_cookie = access
        .redeem(&phone, None, now)
        .unwrap()
        .unwrap()
        .cookie_value;
    let tablet_cookie = access
        .redeem(&tablet, None, now)
        .unwrap()
        .unwrap()
        .cookie_value;
    let waiting = access.issue_ticket(grant(Some("phone")), now).unwrap();

    assert_eq!(
        access.drop_unknown(&HashSet::from(["tablet".to_owned()])),
        1
    );
    assert!(access.session(&phone_cookie, now).is_none());
    assert!(access.session(&tablet_cookie, now).is_some());
    assert!(access.redeem(&waiting, None, now).unwrap().is_none());
}

#[test]
fn closing_a_slot_clears_every_cookie() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let ticket = access.issue_ticket(grant(None), now).unwrap();
    let cookie = access
        .redeem(&ticket, None, now)
        .unwrap()
        .unwrap()
        .cookie_value;

    access.clear();

    assert!(access.session(&cookie, now).is_none());
}

#[test]
fn waiting_tickets_are_capped_so_memory_stays_bounded() {
    let access = SlotAccess::default();
    let now = Instant::now();

    for _ in 0..MAX_TICKETS {
        access.issue_ticket(grant(None), now).unwrap();
    }

    assert_eq!(
        access.issue_ticket(grant(None), now),
        Err(AccessError::Full)
    );
    assert!(access.issue_ticket(grant(None), now + secs(61)).is_ok());
}

#[test]
fn only_a_device_cookie_or_ticket_counts_as_an_owner() {
    let access = SlotAccess::default();
    let now = Instant::now();

    access.issue_ticket(grant(None), now).unwrap();
    assert!(!access.has_owners());

    access.issue_ticket(grant(Some("a")), now).unwrap();
    assert!(access.has_owners());
}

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

#[test]
fn the_host_keeps_its_cookie_when_no_device_is_known() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let ticket = access.issue_ticket(grant(None), now).unwrap();
    let cookie = access
        .redeem(&ticket, None, now)
        .unwrap()
        .unwrap()
        .cookie_value;

    assert_eq!(access.drop_unknown(&HashSet::new()), 0);
    assert!(access.session(&cookie, now).is_some());
}

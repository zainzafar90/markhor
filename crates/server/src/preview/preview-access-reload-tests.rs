use super::*;

fn grant(owner: Option<&str>) -> Grant {
    Grant {
        owner: owner.map(str::to_owned),
        path: "/".to_owned(),
        ui_origin: None,
    }
}

fn sign_in(
    access: &SlotAccess,
    owner: Option<&str>,
    previous: Option<&str>,
    now: Instant,
) -> String {
    let ticket = access.issue_ticket(grant(owner), now).unwrap();

    access
        .redeem(&ticket, previous, now)
        .unwrap()
        .unwrap()
        .cookie_value
}

#[test]
fn reloading_with_a_cookie_replaces_its_session_so_the_table_never_fills() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let mut cookie = sign_in(&access, Some("phone"), None, now);

    for _ in 0..(MAX_SESSIONS * 2) {
        cookie = sign_in(&access, Some("phone"), Some(&cookie), now);
    }

    assert!(access.session(&cookie, now).is_some());
}

#[tokio::test]
async fn the_replaced_session_ends_what_it_had_open() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let old = sign_in(&access, Some("phone"), None, now);
    let session = access.session(&old, now).unwrap();

    sign_in(&access, Some("phone"), Some(&old), now);

    assert!(access.session(&old, now).is_none());
    assert!(
        tokio::time::timeout(Duration::from_secs(1), session.end.ended())
            .await
            .is_ok()
    );
}

#[test]
fn a_cookie_of_another_device_is_never_replaced_by_a_sign_in() {
    let access = SlotAccess::default();
    let now = Instant::now();
    let tablet = sign_in(&access, Some("tablet"), None, now);

    sign_in(&access, Some("phone"), Some(&tablet), now);

    assert!(access.session(&tablet, now).is_some());
}

#[test]
fn a_full_table_of_other_cookies_still_refuses_a_new_sign_in() {
    let access = SlotAccess::default();
    let now = Instant::now();

    for _ in 0..MAX_SESSIONS {
        sign_in(&access, Some("phone"), None, now);
    }

    let ticket = access.issue_ticket(grant(Some("phone")), now).unwrap();

    assert_eq!(
        access.redeem(&ticket, None, now).err(),
        Some(AccessError::Full)
    );
}

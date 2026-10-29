use std::cell::RefCell;

use super::*;

fn pairing(origin: &str) -> Pairing {
    Pairing {
        origin: origin.to_owned(),
        token: Some(format!("{origin}-token")),
    }
}

#[test]
fn navigation_and_window_failures_restore_durable_pairing_and_old_grant() {
    for failure in ["navigation failed", "window creation failed"] {
        let state = MobileState::default();
        let mut old = None;
        let mut candidate = None;

        state
            .commit(
                Ok(pairing("https://old.test")),
                |_| Ok(()),
                |grant| {
                    old = Some(grant.clone());
                    Ok(())
                },
            )
            .unwrap();

        let disk = RefCell::new(Some(pairing("https://old.test")));
        let result = state.switch(
            Ok(pairing("https://new.test")),
            || Ok(disk.borrow().clone()),
            |next| {
                *disk.borrow_mut() = next.cloned();
                Ok(())
            },
            |grant| {
                candidate = Some(grant.clone());
                Ok(())
            },
            || Err(failure.to_owned()),
        );

        assert_eq!(result, Err(failure.to_owned()));
        assert_eq!(state.origin().as_deref(), Some("https://old.test"));
        assert_eq!(disk.borrow().as_ref().unwrap().origin, "https://old.test");
        assert_eq!(
            disk.borrow().as_ref().unwrap().token.as_deref(),
            Some("https://old.test-token")
        );
        assert!(
            state
                .with_grant(
                    &Url::parse("https://old.test").unwrap(),
                    &[old.unwrap()],
                    |_| Ok(())
                )
                .is_ok()
        );

        let candidate = candidate.unwrap();

        state
            .commit(Ok(pairing("https://new.test")), |_| Ok(()), |_| Ok(()))
            .unwrap();
        assert!(
            state
                .with_grant(
                    &Url::parse("https://new.test").unwrap(),
                    &[candidate],
                    |_| Ok(())
                )
                .is_err()
        );
    }
}

#[test]
fn failed_first_pairing_restores_absence_without_resurrecting_legacy_state() {
    let state = MobileState::default();
    let disk = RefCell::new(None);

    assert!(
        state
            .switch(
                Ok(pairing("https://new.test")),
                || Ok(disk.borrow().clone()),
                |next| {
                    *disk.borrow_mut() = next.cloned();
                    Ok(())
                },
                |_| Ok(()),
                || Err("window failed".to_owned()),
            )
            .is_err()
    );
    assert!(disk.borrow().is_none());
    assert!(state.origin().is_none());
}

#[test]
fn rollback_preserves_saved_legacy_pairing_even_when_no_origin_is_active() {
    let state = MobileState::default();
    let disk = RefCell::new(Some(pairing("http://legacy.test")));

    assert!(
        state
            .switch(
                Ok(pairing("https://new.test")),
                || Ok(disk.borrow().clone()),
                |next| {
                    *disk.borrow_mut() = next.cloned();
                    Ok(())
                },
                |_| Ok(()),
                || Err("navigation failed".to_owned()),
            )
            .is_err()
    );
    assert_eq!(disk.borrow().as_ref().unwrap().origin, "http://legacy.test");
    assert!(state.origin().is_none());
}

#[test]
fn rollback_write_failure_is_reported_and_revokes_the_candidate_grant() {
    let state = MobileState::default();
    let mut candidate = None;
    let error = state
        .switch(
            Ok(pairing("https://new.test")),
            || Ok(None),
            |next| match next {
                Some(_) => Ok(()),
                None => Err("locked".to_owned()),
            },
            |grant| {
                candidate = Some(grant.clone());
                Ok(())
            },
            || Err("navigation failed".to_owned()),
        )
        .unwrap_err();

    assert!(error.contains("Cannot restore"));
    assert!(state.origin().is_none());
    assert!(
        state
            .with_grant(
                &Url::parse("https://new.test").unwrap(),
                &[candidate.unwrap()],
                |_| Ok(())
            )
            .is_err()
    );
}

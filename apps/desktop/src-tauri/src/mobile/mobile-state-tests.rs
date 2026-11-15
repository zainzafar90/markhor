use super::*;

fn pairing(origin: &str) -> Pairing {
    Pairing {
        origin: origin.to_owned(),
        token: Some("token".to_owned()),
    }
}

#[test]
fn failed_durable_write_preserves_the_working_pairing() {
    let state = MobileState::default();

    state
        .commit(Ok(pairing("https://old.test")), |_| Ok(()), |_| Ok(()))
        .unwrap();
    assert!(
        state
            .commit(
                Ok(pairing("https://new.test")),
                |_| Err("locked".to_owned()),
                |_| Ok(())
            )
            .is_err()
    );
    assert_eq!(state.origin().as_deref(), Some("https://old.test"));
}

#[test]
fn origin_switch_revokes_old_and_queued_grants() {
    let state = MobileState::default();
    let mut old = None;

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

    let grants = [old.unwrap()];
    let old_page = Url::parse("https://old.test/").unwrap();

    assert!(state.with_grant(&old_page, &grants, |_| Ok(())).is_ok());
    state
        .commit(Ok(pairing("https://new.test")), |_| Ok(()), |_| Ok(()))
        .unwrap();
    assert!(state.with_grant(&old_page, &grants, |_| Ok(())).is_err());
    assert!(
        state
            .with_grant(
                &Url::parse("https://new.test").unwrap(),
                &grants,
                |_| Ok(())
            )
            .is_err()
    );
    state
        .commit(Ok(pairing("https://old.test")), |_| Ok(()), |_| Ok(()))
        .unwrap();
    assert!(state.with_grant(&old_page, &grants, |_| Ok(())).is_err());
}

#[test]
fn local_and_unpaired_pages_cannot_use_remote_grants() {
    let state = MobileState::default();
    let mut grants = Vec::new();

    state
        .commit(
            Ok(pairing("https://server.test")),
            |_| Ok(()),
            |grant| {
                grants.push(grant.clone());
                Ok(())
            },
        )
        .unwrap();

    for address in [
        "tauri://localhost",
        "https://tauri.localhost",
        "https://evil.test",
        "https://server.test/page/0123456789abcdef0123456789abcdef",
        "https://server.test/page/0123456789abcdef0123456789abcdef/content",
    ] {
        assert!(
            state
                .with_grant(&Url::parse(address).unwrap(), &grants, |_| Ok(()))
                .is_err()
        );
    }
}

#[test]
fn failed_claim_never_writes_or_replaces_the_pairing() {
    let state = MobileState::default();

    state
        .commit(Ok(pairing("https://working.test")), |_| Ok(()), |_| Ok(()))
        .unwrap();
    let result = state.commit(
        Err("claim refused".to_owned()),
        |_| panic!("cannot persist failed claim"),
        |_| panic!("cannot grant failed claim"),
    );

    assert_eq!(result, Err("claim refused".to_owned()));
    assert_eq!(state.origin().as_deref(), Some("https://working.test"));
}

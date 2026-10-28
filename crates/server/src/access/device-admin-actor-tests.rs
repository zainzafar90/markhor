#![allow(clippy::unwrap_used)]

use super::*;
use crate::access::device_capability::Capability;
use crate::access::device_pairing::{claim_pairing, start_pairing, start_pairing_as};
use crate::access::device_store::list_devices;

fn paired(dir: &std::path::Path, name: &str, owner: bool) -> String {
    let code = start_pairing(dir, name, 1_000, owner).unwrap();

    claim_pairing(dir, &code, 1_001, None)
        .unwrap()
        .unwrap()
        .device_id
}

#[test]
fn a_demoted_or_revoked_asker_is_refused_inside_the_locked_write() {
    let dir = tempfile::tempdir().unwrap();
    let first = paired(dir.path(), "first", true);
    let second = paired(dir.path(), "second", true);
    let guest = paired(dir.path(), "guest", false);
    let rename = |actor: &str| rename_as(dir.path(), Some(actor), &guest, "taken").unwrap();

    set_owner(dir.path(), &first, false).unwrap();

    assert_eq!(rename(&first), Outcome::NotOwner);
    assert_eq!(rename(&guest), Outcome::NotOwner);

    revoke_as(dir.path(), None, &second, true).unwrap();

    assert_eq!(rename(&second), Outcome::NotOwner);
    assert_eq!(
        switch_as(dir.path(), Some(&second), &guest, Capability::Hub, true).unwrap(),
        Outcome::NotOwner
    );
    assert_eq!(
        start_pairing_as(dir.path(), Some(&second), "x", 1_000).unwrap(),
        None
    );
    assert!(
        list_devices(dir.path())
            .unwrap()
            .iter()
            .all(|device| device.name != "taken" && !device.capabilities.has(Capability::Hub))
    );
}

#[test]
fn force_revokes_the_last_owner_and_the_host_is_always_permitted() {
    let dir = tempfile::tempdir().unwrap();
    let only = paired(dir.path(), "only", true);

    assert_eq!(
        rename_as(dir.path(), None, &only, "renamed").unwrap(),
        Outcome::Done
    );
    assert_eq!(
        revoke_as(dir.path(), None, &only, true).unwrap(),
        Outcome::Done
    );
    assert!(list_devices(dir.path()).unwrap().is_empty());
}

#[test]
fn a_failed_push_cleanup_is_reported_as_partial_and_a_retry_finishes_it() {
    let dir = tempfile::tempdir().unwrap();
    let phone = paired(dir.path(), "phone", false);

    paired(dir.path(), "mac", true);

    let broken = revoke_with(
        dir.path(),
        None,
        &phone,
        false,
        |_, _| Err("db busy".into()),
    );

    assert_eq!(broken.unwrap(), Outcome::CleanupFailed);
    assert_eq!(list_devices(dir.path()).unwrap().len(), 1);

    let retry = revoke_with(dir.path(), None, &phone, false, |_, _| Ok(2));

    assert_eq!(retry.unwrap(), Outcome::Done);

    let nothing = revoke_with(dir.path(), None, &phone, false, |_, _| Ok(0));

    assert_eq!(nothing.unwrap(), Outcome::NotFound);
}

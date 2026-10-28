use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::access::device_hub::mint_hub_device;
use crate::access::device_pairing::{claim_pairing, start_pairing};
use crate::access::device_store::{device_state, list_devices, mint_device};

fn owner_flags(dir: &std::path::Path) -> Vec<bool> {
    list_devices(dir)
        .unwrap()
        .iter()
        .map(|device| device.owner)
        .collect()
}

fn paired(dir: &std::path::Path, name: &str, owner: bool) -> String {
    let code = start_pairing(dir, name, 1_000, owner).unwrap();

    claim_pairing(dir, &code, 1_001, None)
        .unwrap()
        .unwrap()
        .device_id
}

#[test]
fn devices_saved_before_owners_existed_load_as_owners_except_hubs() {
    let dir = tempfile::tempdir().unwrap();
    let legacy = r#"{"devices":[
        {"device_id":"aaaaaaaaaaaa","name":"phone","created_at_unix":5,"token_sha256":"x"},
        {"device_id":"bbbbbbbbbbbb","name":"hub","created_at_unix":6,"token_sha256":"y","hub":true}
    ],"pairings":[]}"#;

    let path = dir.path().join("devices.json");

    std::fs::write(&path, legacy).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();

    assert_eq!(owner_flags(dir.path()), vec![true, false]);
}

#[test]
fn a_machine_made_device_is_an_owner_and_a_hub_token_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let cli = mint_device(dir.path(), "from the cli").unwrap();

    mint_hub_device(dir.path(), "vps-hub").unwrap();

    assert_eq!(owner_flags(dir.path()), vec![true, false]);
    assert!(device_state(dir.path(), &cli.token).unwrap().unwrap().owner);
}

#[test]
fn a_link_made_by_an_owner_device_pairs_a_non_owner() {
    let dir = tempfile::tempdir().unwrap();

    paired(dir.path(), "cli-paired", true);
    paired(dir.path(), "link-paired", false);

    assert_eq!(owner_flags(dir.path()), vec![true, false]);
}

#[test]
fn the_last_owner_cannot_be_revoked_so_the_file_is_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let only = paired(dir.path(), "only owner", true);
    let guest = paired(dir.path(), "guest", false);
    let before = std::fs::read(dir.path().join("devices.json")).unwrap();

    assert_eq!(
        revoke_as(dir.path(), None, &only, false).unwrap(),
        Outcome::LastOwner
    );
    assert_eq!(
        std::fs::read(dir.path().join("devices.json")).unwrap(),
        before
    );
    assert_eq!(
        revoke_as(dir.path(), None, &guest, false).unwrap(),
        Outcome::Done
    );
}

#[test]
fn an_owner_can_be_revoked_while_another_owner_remains() {
    let dir = tempfile::tempdir().unwrap();
    let first = paired(dir.path(), "first", true);

    paired(dir.path(), "second", true);

    assert_eq!(
        revoke_as(dir.path(), None, &first, false).unwrap(),
        Outcome::Done
    );
    assert_eq!(list_devices(dir.path()).unwrap().len(), 1);
}

#[test]
fn the_last_owner_cannot_be_demoted_but_a_second_owner_can() {
    let dir = tempfile::tempdir().unwrap();
    let first = paired(dir.path(), "first", true);
    let guest = paired(dir.path(), "guest", false);

    assert_eq!(
        set_owner(dir.path(), &first, false).unwrap(),
        Outcome::LastOwner
    );
    assert_eq!(set_owner(dir.path(), &guest, true).unwrap(), Outcome::Done);
    assert_eq!(set_owner(dir.path(), &first, false).unwrap(), Outcome::Done);
    assert_eq!(owner_flags(dir.path()), vec![false, true]);
}

#[test]
fn an_unknown_id_is_not_found_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();

    paired(dir.path(), "only owner", true);

    assert_eq!(
        revoke_as(dir.path(), None, "nope", false).unwrap(),
        Outcome::NotFound
    );
    assert_eq!(
        set_owner(dir.path(), "nope", true).unwrap(),
        Outcome::NotFound
    );
    assert_eq!(list_devices(dir.path()).unwrap().len(), 1);
}

#[test]
fn revoking_yourself_needs_the_confirm_flag() {
    assert!(self_revoke_unconfirmed(Some("me"), "me", false));
    assert!(!self_revoke_unconfirmed(Some("me"), "me", true));
    assert!(!self_revoke_unconfirmed(Some("me"), "you", false));
    assert!(!self_revoke_unconfirmed(None, "me", false));
}

#![allow(clippy::unwrap_used)]

use super::*;
use crate::access::device_admin::{revoke_as, set_owner};
use crate::access::device_capability::Capability;
use crate::access::device_hub::mint_hub_device;
use crate::access::device_pairing::{claim_pairing, start_pairing};
use crate::access::device_store::{change, list_devices, mint_device, set_device_capability};

/* previous release's devices.json rules, word for word */
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct OldDevice {
    device_id: String,
    name: String,
    created_at_unix: u64,
    token_sha256: String,
    #[serde(default)]
    terminal: bool,
    #[serde(default)]
    hub: bool,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct OldPairing {
    code_sha256: String,
    name: String,
    expires_at_unix: u64,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct OldFile {
    devices: Vec<OldDevice>,
    pairings: Vec<OldPairing>,
}

fn flags(dir: &Path) -> Vec<(bool, Option<u64>)> {
    list_devices(dir)
        .unwrap()
        .iter()
        .map(|device| (device.owner, device.last_seen_unix))
        .collect()
}

#[test]
fn a_file_written_now_loads_under_the_previous_releases_rules() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();

    mint_hub_device(dir.path(), "hub").unwrap();
    start_pairing(dir.path(), "link", 1_000, false).unwrap();
    set_owner(dir.path(), &phone.device_id, true).unwrap();

    let text = std::fs::read_to_string(dir.path().join("devices.json")).unwrap();
    let old: OldFile = serde_json::from_str(&text).unwrap();

    assert_eq!((old.devices.len(), old.pairings.len()), (2, 1));
    assert!(!text.contains("owner") && !text.contains("last_seen") && !text.contains("kind"));
}

#[test]
fn owner_seen_time_and_guest_links_survive_a_reload() {
    let dir = tempfile::tempdir().unwrap();
    let code = start_pairing(dir.path(), "guest", 1_000, false).unwrap();

    mint_device(dir.path(), "owner").unwrap();

    let guest = claim_pairing(dir.path(), &code, 1_001, None)
        .unwrap()
        .unwrap();
    let hub = mint_hub_device(dir.path(), "hub").unwrap();

    change(dir.path(), |file| {
        file.devices[0].last_seen_unix = Some(55);

        Ok(())
    })
    .unwrap();

    assert_eq!(
        flags(dir.path()),
        vec![(true, Some(55)), (false, None), (false, None)]
    );
    assert_ne!(guest.device_id, hub.device_id);
}

#[test]
fn a_device_with_no_entry_gets_the_default_role() {
    let dir = tempfile::tempdir().unwrap();
    let guest_code = start_pairing(dir.path(), "guest", 1_000, false).unwrap();

    claim_pairing(dir.path(), &guest_code, 1_001, None).unwrap();
    mint_device(dir.path(), "keeper").unwrap();
    std::fs::remove_file(meta_path(dir.path())).unwrap();

    assert_eq!(flags(dir.path()), vec![(true, None), (true, None)]);
}

#[test]
fn a_revoked_devices_entry_is_pruned_and_never_loosens_anyone_else() {
    let dir = tempfile::tempdir().unwrap();
    let gone = mint_device(dir.path(), "gone").unwrap();

    mint_device(dir.path(), "kept").unwrap();
    revoke_as(dir.path(), None, &gone.device_id, true).unwrap();

    let meta: DeviceMeta = read_meta(dir.path()).unwrap();

    assert_eq!(meta.devices.len(), 1);
    assert!(!meta.devices.contains_key(&gone.device_id));
}

#[test]
fn stale_entries_are_kept_while_the_new_file_is_not_yet_written() {
    let mut old = DeviceMeta::default();
    let mut fresh = DeviceMeta::default();

    old.guest_pairings.insert("aa".into());
    fresh.guest_pairings.insert("bb".into());

    let (merged, grew) = fresh.keeping_stale(&old);

    assert!(grew);
    assert_eq!(merged.guest_pairings.len(), 2);
}

fn preview_on(dir: &Path) -> bool {
    list_devices(dir).unwrap()[0]
        .capabilities
        .has(Capability::Preview)
}

#[test]
fn a_new_device_has_preview_off_and_the_switch_survives_a_reload() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();

    assert!(!preview_on(dir.path()));

    set_device_capability(dir.path(), &phone.device_id, Capability::Preview, true).unwrap();

    assert!(preview_on(dir.path()));
}

#[test]
fn a_device_from_before_the_switch_keeps_preview_on() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let entry = serde_json::json!({ "devices": { phone.device_id: { "owner": true } } });

    std::fs::remove_file(meta_path(dir.path())).unwrap();

    assert!(preview_on(dir.path()));

    crate::access::private_file::write_private_json(&meta_path(dir.path()), &entry).unwrap();

    assert!(preview_on(dir.path()));
}

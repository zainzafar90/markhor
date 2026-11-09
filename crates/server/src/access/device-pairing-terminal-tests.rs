#![allow(clippy::unwrap_used)]

use super::*;
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;

fn terminal_on(dir: &Path) -> Vec<bool> {
    list_devices(dir)
        .unwrap()
        .iter()
        .map(|device| device.capabilities.has(Capability::Terminal))
        .collect()
}

#[test]
fn a_link_made_with_the_terminal_grant_pairs_a_device_with_the_terminal_on() {
    let dir = tempfile::tempdir().unwrap();
    let code = start_pairing_granting(dir.path(), "mac", 1_000, true, Grant::Terminal).unwrap();

    claim_pairing(dir.path(), &code, 1_001, None).unwrap();

    assert_eq!(terminal_on(dir.path()), vec![true]);
}

#[test]
fn a_link_with_no_grant_pairs_a_device_with_the_terminal_off() {
    let dir = tempfile::tempdir().unwrap();
    let code = start_pairing(dir.path(), "phone", 1_000, true).unwrap();

    claim_pairing(dir.path(), &code, 1_001, None).unwrap();

    assert_eq!(terminal_on(dir.path()), vec![false]);
}

#[test]
fn the_grant_waits_across_a_reload_and_only_the_granted_link_gets_it() {
    let dir = tempfile::tempdir().unwrap();
    let granted = start_pairing_granting(dir.path(), "mac", 1_000, true, Grant::Terminal).unwrap();
    let plain = start_pairing(dir.path(), "phone", 1_000, true).unwrap();

    claim_pairing(dir.path(), &plain, 1_001, None).unwrap();
    claim_pairing(dir.path(), &granted, 1_002, None).unwrap();

    assert_eq!(terminal_on(dir.path()), vec![false, true]);
}

#[test]
fn devices_json_stays_readable_by_the_previous_release() {
    let dir = tempfile::tempdir().unwrap();

    start_pairing_granting(dir.path(), "mac", 1_000, true, Grant::Terminal).unwrap();

    let text = std::fs::read_to_string(dir.path().join("devices.json")).unwrap();

    assert!(!text.contains("terminal"), "{text}");
}

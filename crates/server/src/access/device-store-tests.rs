use super::*;
use crate::access::device_hub::mint_hub_device;
use crate::access::device_pairing::{PAIRING_TTL_SECS, claim_pairing, start_pairing};

fn device_is_active(dir: &Path, token: &str) -> Result<bool, String> {
    Ok(device_state(dir, token)?.is_some())
}

fn set_device_terminal(dir: &Path, id: &str, enabled: bool) -> Result<bool, String> {
    set_device_capability(dir, id, Capability::Terminal, enabled)
}

fn device_terminal_enabled(dir: &Path, id: &str) -> Result<bool, String> {
    Ok(list_devices(dir)?
        .iter()
        .any(|device| device.device_id == id && device.capabilities.has(Capability::Terminal)))
}

#[test]
fn pairing_code_works_once_and_never_after_expiry() {
    let dir = tempfile::tempdir().unwrap();
    let code = start_pairing(dir.path(), "phone", 1_000, true).unwrap();
    let late = start_pairing(dir.path(), "tablet", 1_000, true).unwrap();
    let minted = claim_pairing(dir.path(), &code, 1_001, None)
        .unwrap()
        .unwrap();

    assert!(device_is_active(dir.path(), &minted.token).unwrap());
    assert!(
        claim_pairing(dir.path(), &code, 1_002, None)
            .unwrap()
            .is_none()
    );
    assert!(
        claim_pairing(dir.path(), &late, 1_000 + PAIRING_TTL_SECS, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn revoked_device_stops_matching_and_others_stay() {
    let dir = tempfile::tempdir().unwrap();
    let kept = mint_device(dir.path(), "hub").unwrap();
    let gone = mint_device(dir.path(), "old phone").unwrap();

    assert!(revoke_device(dir.path(), &gone.device_id).unwrap());
    assert!(!revoke_device(dir.path(), &gone.device_id).unwrap());
    assert!(!device_is_active(dir.path(), &gone.token).unwrap());
    assert!(device_is_active(dir.path(), &kept.token).unwrap());
}

#[test]
fn a_new_device_has_no_terminal_access() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    assert!(!device_terminal_enabled(dir.path(), &minted.device_id).unwrap());
}

#[test]
fn terminal_access_turns_on_and_off_for_one_device_only() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let laptop = mint_device(dir.path(), "laptop").unwrap();

    assert!(set_device_terminal(dir.path(), &phone.device_id, true).unwrap());
    assert!(device_terminal_enabled(dir.path(), &phone.device_id).unwrap());
    assert!(!device_terminal_enabled(dir.path(), &laptop.device_id).unwrap());
    assert!(set_device_terminal(dir.path(), &phone.device_id, false).unwrap());
    assert!(!device_terminal_enabled(dir.path(), &phone.device_id).unwrap());
}

#[test]
fn turning_terminal_on_for_an_unknown_device_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();

    mint_device(dir.path(), "phone").unwrap();

    assert!(!set_device_terminal(dir.path(), "no-such-device", true).unwrap());
}

#[test]
fn an_off_switch_is_not_written_so_old_files_and_new_ones_match() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();
    let text = std::fs::read_to_string(dir.path().join("devices.json")).unwrap();

    assert!(!text.contains("terminal"));
    assert!(!device_terminal_enabled(dir.path(), &minted.device_id).unwrap());
}

#[test]
fn a_revoked_device_loses_terminal_access_with_its_record() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    set_device_terminal(dir.path(), &minted.device_id, true).unwrap();
    revoke_device(dir.path(), &minted.device_id).unwrap();

    assert!(!device_terminal_enabled(dir.path(), &minted.device_id).unwrap());
}

#[test]
fn a_state_read_gives_the_id_and_capabilities_of_an_active_token_only() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();

    set_device_terminal(dir.path(), &phone.device_id, true).unwrap();

    let state = device_state(dir.path(), &phone.token).unwrap().unwrap();

    assert_eq!(state.device_id, phone.device_id);
    assert!(state.capabilities.has(Capability::Terminal));
    assert!(device_state(dir.path(), "zdev_nope").unwrap().is_none());
}

#[test]
fn a_file_with_the_legacy_terminal_key_is_rewritten_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let laptop = mint_device(dir.path(), "laptop").unwrap();

    set_device_terminal(dir.path(), &phone.device_id, true).unwrap();

    let path = dir.path().join("devices.json");
    let before = std::fs::read_to_string(&path).unwrap();

    set_device_terminal(dir.path(), &phone.device_id, true).unwrap();
    set_device_terminal(dir.path(), &laptop.device_id, false).unwrap();

    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    assert_eq!(before.matches("\"terminal\"").count(), 1);
}

#[test]
fn a_hub_token_is_minted_with_the_hub_capability_and_a_user_device_without() {
    let dir = tempfile::tempdir().unwrap();
    let hub = mint_hub_device(dir.path(), "vps-hub").unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let state = |token: &str| device_state(dir.path(), token).unwrap().unwrap();

    assert!(state(&hub.token).capabilities.has(Capability::Hub));
    assert!(!state(&phone.token).capabilities.has(Capability::Hub));
}

#[test]
fn an_existing_device_can_be_marked_and_unmarked_as_the_hub() {
    let dir = tempfile::tempdir().unwrap();
    let old = mint_device(dir.path(), "vps-hub").unwrap();

    assert!(set_device_capability(dir.path(), &old.device_id, Capability::Hub, true).unwrap());
    assert!(
        device_state(dir.path(), &old.token)
            .unwrap()
            .unwrap()
            .capabilities
            .has(Capability::Hub)
    );
    assert!(set_device_capability(dir.path(), &old.device_id, Capability::Hub, false).unwrap());
    assert!(
        !device_state(dir.path(), &old.token)
            .unwrap()
            .unwrap()
            .capabilities
            .has(Capability::Hub)
    );
}

#[test]
fn a_revoke_waits_for_a_held_device_lock_and_then_lands() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_hub_device(dir.path(), "vps").unwrap();
    let held = hold_devices(dir.path()).unwrap();
    let path = dir.path().to_owned();
    let id = minted.device_id.clone();
    let revoke = std::thread::spawn(move || revoke_device(&path, &id));

    std::thread::sleep(std::time::Duration::from_millis(200));

    assert!(!revoke.is_finished(), "the revoke ran under a held lock");

    drop(held);

    assert!(revoke.join().unwrap().unwrap());
}

#[test]
fn held_device_locks_do_not_block_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let first = hold_devices(dir.path()).unwrap();
    let second = hold_devices(dir.path()).unwrap();

    drop((first, second));
}

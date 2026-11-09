use super::*;
use crate::access::device_rename::rename_device;
use crate::access::device_store::{device_state, list_devices, mint_device, revoke_device};

#[test]
fn repeat_reads_load_the_files_once() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    for _ in 0..3 {
        assert!(device_state(dir.path(), &minted.token).unwrap().is_some());
    }

    assert_eq!(cache_loads(dir.path()), 1);
}

#[test]
fn a_revoked_device_is_refused_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    assert!(device_state(dir.path(), &minted.token).unwrap().is_some());
    assert!(revoke_device(dir.path(), &minted.device_id).unwrap());
    assert!(device_state(dir.path(), &minted.token).unwrap().is_none());
}

#[test]
fn a_rename_shows_on_the_next_read() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    assert_eq!(list_devices(dir.path()).unwrap()[0].name, "phone");
    assert!(rename_device(dir.path(), &minted.device_id, "tablet").unwrap());
    assert_eq!(list_devices(dir.path()).unwrap()[0].name, "tablet");
}

#[test]
fn a_write_from_another_process_is_seen() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();
    let path = dir.path().join("devices.json");

    assert!(device_state(dir.path(), &minted.token).unwrap().is_some());

    let mut file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();

    file["devices"] = serde_json::json!([]);

    crate::access::private_file::write_private_json(&path, &file).unwrap();

    assert!(device_state(dir.path(), &minted.token).unwrap().is_none());
}

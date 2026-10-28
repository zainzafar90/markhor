use super::*;
use crate::access::device_store::{device_state, list_devices, mint_device};

fn devices_json(dir: &Path) -> Vec<u8> {
    std::fs::read(dir.join("devices.json")).unwrap()
}

#[test]
fn rename_changes_only_the_name() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "paired device").unwrap();
    let before = list_devices(dir.path()).unwrap().remove(0);

    assert!(rename_device(dir.path(), &minted.device_id, "Zain's iPhone").unwrap());

    let after = list_devices(dir.path()).unwrap().remove(0);

    assert_eq!(after.name, "Zain's iPhone");
    assert_eq!(after.device_id, before.device_id);
    assert_eq!(after.token_sha256, before.token_sha256);
    assert_eq!(after.created_at_unix, before.created_at_unix);
    assert_eq!(after.capabilities, before.capabilities);
    assert!(device_state(dir.path(), &minted.token).unwrap().is_some());
}

#[test]
fn rename_of_an_unknown_id_returns_false() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    assert!(!rename_device(dir.path(), "nope", "tablet").unwrap());
    assert_eq!(list_devices(dir.path()).unwrap()[0].name, "phone");
    assert!(device_state(dir.path(), &minted.token).unwrap().is_some());
}

#[test]
fn rename_refuses_bad_names_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();
    let before = devices_json(dir.path());

    for bad in ["", "   ", "a\tb", "a\nb"] {
        assert!(
            rename_device(dir.path(), &minted.device_id, bad).is_err(),
            "{bad:?}"
        );
        assert_eq!(devices_json(dir.path()), before, "{bad:?}");
    }
}

#[test]
fn rename_trims_surrounding_whitespace() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();

    assert!(rename_device(dir.path(), &minted.device_id, "  tablet \n").unwrap());
    assert_eq!(list_devices(dir.path()).unwrap()[0].name, "tablet");
}

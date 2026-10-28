use super::*;
use crate::access::device_capability::Capability;
use crate::access::device_store::{device_state, list_devices, mint_device, set_device_capability};

fn devices_json(dir: &Path) -> Vec<u8> {
    std::fs::read(dir.join("devices.json")).unwrap()
}

#[test]
fn rename_changes_only_the_name() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "paired device").unwrap();
    let other = mint_device(dir.path(), "laptop").unwrap();

    set_device_capability(dir.path(), &minted.device_id, Capability::Terminal, true).unwrap();
    set_device_capability(dir.path(), &minted.device_id, Capability::Hub, true).unwrap();

    let before = list_devices(dir.path()).unwrap();

    assert!(rename_device(dir.path(), &minted.device_id, "Zain's iPhone").unwrap());

    let after = list_devices(dir.path()).unwrap();

    assert_eq!(after[0].name, "Zain's iPhone");
    assert_eq!(after[0].device_id, before[0].device_id);
    assert_eq!(after[0].token_sha256, before[0].token_sha256);
    assert_eq!(after[0].created_at_unix, before[0].created_at_unix);
    assert_eq!(after[0].capabilities, before[0].capabilities);
    assert_eq!(after[1].name, "laptop");
    assert_eq!(after[1].token_sha256, before[1].token_sha256);
    assert_eq!(after[1].capabilities, before[1].capabilities);
    assert!(device_state(dir.path(), &minted.token).unwrap().is_some());
    assert!(device_state(dir.path(), &other.token).unwrap().is_some());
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

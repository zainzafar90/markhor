use std::sync::Arc;

use crate::ffi::ffi_traits::CredentialVault;
use crate::fleet::fleet_kit::{Vaults, open};
use crate::fleet::fleet_slot::PRIMARY;

#[tokio::test(flavor = "multi_thread")]
async fn clearing_unreadable_servers_wipes_their_folder_and_leaves_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let folder = dir.path().join("servers").join(&id);

    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("outbox-marker"), "unsent").unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.slot(&id).save("not a pairing".into()).unwrap();

    let fleet = open(dir.path(), &vaults);

    assert_eq!(fleet.unreadable_server_count(), 1);
    assert_eq!(fleet.clear_unreadable_servers().unwrap(), 1);
    assert_eq!(fleet.unreadable_server_count(), 0);
    assert_eq!(*vaults.slot(&id).0.lock().unwrap(), None);
    assert!(!folder.exists());
    assert!(vaults.slot(PRIMARY).0.lock().unwrap().is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn clearing_leaves_a_readable_server_alone() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let folder = dir.path().join("servers").join(&id);

    std::fs::create_dir_all(&folder).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.paired(&id, "https://vps.test");

    let fleet = open(dir.path(), &vaults);

    assert_eq!(fleet.clear_unreadable_servers().unwrap(), 0);
    assert!(folder.exists());
    assert!(vaults.slot(&id).0.lock().unwrap().is_some());
}

use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::ffi::ffi_traits::{CredentialVault, VaultFactory};
use crate::fleet::fleet_kit::{ENV_B, FlakyVault, Vaults, config, open, pair_server};
use crate::fleet::fleet_slot::PRIMARY;
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_dispatch_kit::Quiet;

#[tokio::test(flavor = "multi_thread")]
async fn pairing_leaves_an_unreadable_server_and_its_folder_alone() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.slot(&id).save("not a pairing".into()).unwrap();

    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_B, true).await;
    let placed = fleet.pair_claim(server.link("code")).await.unwrap();

    assert_ne!(placed.server_id, id);
    assert_eq!(
        vaults.slot(&id).0.lock().unwrap().as_deref(),
        Some("not a pairing")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn cleanup_keeps_a_slot_that_gained_a_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();

    let fleet = open(dir.path(), &vaults);
    let slot = fleet.inner.slot(&id).unwrap();

    vaults.paired(&id, "https://vps.test");
    fleet.inner.discard(&slot);

    assert!(vaults.slot(&id).0.lock().unwrap().is_some());
    assert!(std::path::Path::new(&slot.dir).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn resuming_keeps_an_unreadable_second_server_and_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let folder = dir.path().join("servers").join(&id);

    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("outbox-marker"), "unsent").unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.slot(&id).save("not a pairing".into()).unwrap();

    let fleet = open(dir.path(), &vaults);

    fleet.resume();

    let reopened = open(dir.path(), &vaults);

    reopened.inner.prune_empty_slots();

    assert_eq!(
        vaults.slot(&id).0.lock().unwrap().as_deref(),
        Some("not a pairing")
    );
    assert!(folder.join("outbox-marker").exists());
}

struct BusySlot {
    vaults: Arc<Vaults>,
    id: String,
    busy: Arc<FlakyVault>,
}

impl VaultFactory for BusySlot {
    fn vault(&self, slot: String) -> Arc<dyn CredentialVault> {
        if slot == self.id {
            return self.busy.clone();
        }

        self.vaults.slot(&slot)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_vault_that_recovers_is_not_taken_for_an_empty_slot() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let busy = Arc::new(FlakyVault::default());
    let pairing = Pairing::new("https://vps.test".into(), Some("token".into()));
    let saved = encode(Some(&pairing)).unwrap();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    busy.save(saved.clone()).unwrap();
    busy.busy.store(true, Ordering::SeqCst);

    let factory = Arc::new(BusySlot {
        vaults,
        id: id.clone(),
        busy: busy.clone(),
    });
    let fleet = MarkhorFleet::new(config(dir.path()), factory, Arc::new(Quiet)).unwrap();
    let server = pair_server(ENV_B, true).await;

    busy.busy.store(false, Ordering::SeqCst);

    let placed = fleet.pair_claim(server.link("code")).await.unwrap();

    assert_ne!(placed.server_id, id);
    assert_eq!(busy.load().unwrap(), Some(saved));
}

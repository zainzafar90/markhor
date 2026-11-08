use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::ffi::ffi_traits::{CredentialVault, VaultError, VaultFactory};
use crate::fleet::fleet_kit::{ENV_B, Vaults, config, dir_text, open, pair_server};
use crate::fleet::fleet_slot::{PRIMARY, list_slots};
use crate::pair::pair_record::encode;
use crate::session::session_dispatch_kit::Quiet;

struct NewSlotsFail(Arc<Vaults>);

impl VaultFactory for NewSlotsFail {
    fn vault(&self, slot: String) -> Arc<dyn CredentialVault> {
        if slot == PRIMARY {
            return self.0.slot(&slot);
        }

        Arc::new(NoRoom)
    }
}

struct NoRoom;

impl CredentialVault for NoRoom {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        Err(VaultError::Transient {
            reason: "no room".into(),
        })
    }

    fn clear(&self) -> Result<(), VaultError> {
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_server_keeps_its_code_when_its_storage_is_broken() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let factory = Arc::new(NewSlotsFail(vaults));
    let fleet = MarkhorFleet::new(config(dir.path()), factory, Arc::new(Quiet)).unwrap();
    let server = pair_server(ENV_B, true).await;

    assert!(fleet.pair_claim(server.link("code")).await.is_err());
    assert_eq!(server.claims.load(Ordering::SeqCst), 0);
    assert_eq!(fleet.servers().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removed_slot_is_not_prepared_again() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.paired(&id, "https://vps.test");

    let fleet = open(dir.path(), &vaults);

    fleet.remove(id.clone()).unwrap();

    let server = pair_server(ENV_B, true).await;

    fleet.pair_claim(server.link("code")).await.unwrap();

    assert!(vaults.slot(&id).0.lock().unwrap().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pruned_slot_leaves_no_vault_entry() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.slot(&id).save(encode(None).unwrap()).unwrap();

    open(dir.path(), &vaults).inner.prune_empty_slots();

    assert!(vaults.slot(&id).0.lock().unwrap().is_none());
    assert_eq!(list_slots(dir_text(&dir)), vec![PRIMARY.to_owned()]);
}

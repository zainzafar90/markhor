use std::sync::Mutex;

use super::*;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::session::session_claim_vault::prepare_storage;

#[derive(Default)]
struct Vault {
    load: Mutex<Option<Result<Option<String>, VaultError>>>,
    calls: Mutex<Vec<String>>,
    save_fails: bool,
}

impl CredentialVault for Vault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        self.load.lock().unwrap().take().unwrap_or(Ok(None))
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        self.calls.lock().unwrap().push(format!("save {record}"));

        if self.save_fails {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        self.calls.lock().unwrap().push("clear".into());

        Ok(())
    }
}

fn vault(load: Result<Option<String>, VaultError>) -> Vault {
    Vault {
        load: Mutex::new(Some(load)),
        ..Vault::default()
    }
}

#[test]
fn an_empty_vault_is_probed_with_a_readable_tombstone() {
    let vault = vault(Ok(None));

    prepare_storage(&vault, &|| true).unwrap();

    assert_eq!(*vault.calls.lock().unwrap(), ["save null"]);
}

#[test]
fn an_existing_record_is_rewritten_as_it_was() {
    let vault = vault(Ok(Some(
        "{\"origin\":\"https://a.test\",\"token\":\"t\"}".into(),
    )));

    prepare_storage(&vault, &|| true).unwrap();

    assert_eq!(vault.calls.lock().unwrap().len(), 1);
    assert!(vault.calls.lock().unwrap()[0].contains("https://a.test"));
}

#[test]
fn a_corrupt_record_is_wiped_then_probed() {
    let vault = vault(Err(VaultError::Corrupt {
        reason: "bad tag".into(),
    }));

    prepare_storage(&vault, &|| true).unwrap();

    assert_eq!(*vault.calls.lock().unwrap(), ["clear", "save null"]);
}

#[test]
fn a_busy_vault_is_never_wiped_and_blocks_the_claim() {
    let vault = vault(Err(VaultError::Transient {
        reason: "locked".into(),
    }));
    let error = prepare_storage(&vault, &|| true).unwrap_err();

    assert!(matches!(
        error,
        CoreError::Storage {
            transient: true,
            ..
        }
    ));
    assert!(vault.calls.lock().unwrap().is_empty());
}

#[test]
fn a_failed_probe_blocks_the_claim() {
    let vault = Vault {
        save_fails: true,
        ..vault(Ok(None))
    };

    assert!(prepare_storage(&vault, &|| true).is_err());
}

#[tokio::test]
async fn a_fresh_claim_begins_the_chat_cache_so_saves_are_accepted() {
    use crate::cache::cache_chats::ChatEntry;
    use crate::chat::chat_delivery_kit::{down, rig};
    use crate::wire::wire_http::{HttpTransport, build_client};

    let rig = rig(|_, _| down());
    let pairing = Pairing::new("https://new.test".into(), Some("t".into()));
    let http = HttpTransport::new(
        build_client("t").unwrap(),
        pairing.origin.clone(),
        "t".into(),
    );

    rig.session.adopt(&pairing, http).unwrap();

    let entry = ChatEntry {
        conversation_id: "c1".into(),
        journal_generation: 1,
        seq: 1,
        next_before: None,
        blocks: Vec::new(),
    };
    let epoch = rig.session.lock().epoch;

    assert!(
        rig.session
            .chat_cache
            .save(epoch, "https://new.test", entry)
            .unwrap()
    );
}

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_traits::CredentialVault;
use crate::pair::pair_record::{Pairing, decode, encode};
use crate::session::session_core::Session;
use crate::session::session_pairing::storage;
use std::sync::PoisonError;

impl Session {
    /* a pairing saved before ids gets one now, and keeps it */
    pub(crate) fn with_id(
        &self,
        vault: &dyn CredentialVault,
        pairing: Option<Pairing>,
    ) -> Result<Option<Pairing>, CoreError> {
        let Some(pairing) = pairing else {
            return Ok(None);
        };

        if !pairing.pairing_id.is_empty() {
            return Ok(Some(pairing));
        }

        let _pairing = self.pairing_lock();
        let _gate = self
            .vault_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        /* the vault may have moved on since it was read; only its current record is stamped */
        let saved = vault.load().map_err(storage)?;
        let Some(mut current) = saved
            .map(|text| decode(&text))
            .transpose()?
            .flatten()
            .filter(|each| each.token.is_some())
        else {
            return Ok(None);
        };

        if !current.pairing_id.is_empty() {
            return Ok(Some(current));
        }

        current.pairing_id = Pairing::new(String::new(), None).pairing_id;
        vault.save(encode(Some(&current))?).map_err(storage)?;

        Ok(Some(current))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use tokio::runtime::Handle;

    use super::*;
    use crate::ffi::ffi_listener::Notifier;
    use crate::ffi::ffi_traits::VaultError;
    use crate::session::session_core::Options;
    use crate::session::session_dispatch_kit::Quiet;

    struct Saved(Mutex<Option<String>>);

    impl CredentialVault for Saved {
        fn load(&self) -> Result<Option<String>, VaultError> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn save(&self, record: String) -> Result<(), VaultError> {
            *self.0.lock().unwrap() = Some(record);

            Ok(())
        }

        fn clear(&self) -> Result<(), VaultError> {
            *self.0.lock().unwrap() = None;

            Ok(())
        }
    }

    #[tokio::test]
    async fn a_pairing_saved_before_ids_gets_one_that_stays() {
        let legacy = r#"{"origin":"https://old.test","token":"tok"}"#;
        let vault = Arc::new(Saved(Mutex::new(Some(legacy.to_owned()))));
        let options = Options {
            user_agent: "test".into(),
            cache_dir: String::new(),
            allow_loopback_http: false,
        };
        let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
        let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();
        let first = session.load_pairing().unwrap().unwrap();
        let second = session.load_pairing().unwrap().unwrap();

        assert!(!first.pairing_id.is_empty());
        assert_eq!(first.pairing_id, second.pairing_id, "saved, so it stays");
        assert!(
            vault
                .0
                .lock()
                .unwrap()
                .as_deref()
                .unwrap()
                .contains(&first.pairing_id)
        );
    }

    struct Moves {
        loads: Mutex<Vec<Option<String>>>,
        saved: Mutex<Vec<String>>,
    }

    impl CredentialVault for Moves {
        fn load(&self) -> Result<Option<String>, VaultError> {
            let mut loads = self.loads.lock().unwrap();

            Ok(if loads.len() > 1 {
                loads.remove(0)
            } else {
                loads[0].clone()
            })
        }

        fn save(&self, record: String) -> Result<(), VaultError> {
            self.saved.lock().unwrap().push(record);

            Ok(())
        }

        fn clear(&self) -> Result<(), VaultError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_pairing_saved_while_a_legacy_one_waits_is_not_overwritten() {
        let newer = r#"{"origin":"https://b.test","token":"tb","pairing_id":"b-id"}"#;
        let vault = Arc::new(Moves {
            loads: Mutex::new(vec![Some(newer.to_owned())]),
            saved: Mutex::new(Vec::new()),
        });
        let options = Options {
            user_agent: "test".into(),
            cache_dir: String::new(),
            allow_loopback_http: false,
        };
        let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
        let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();
        let legacy = Pairing {
            origin: "https://a.test".into(),
            token: Some("ta".into()),
            pairing_id: String::new(),
        };
        let got = session
            .with_id(vault.as_ref(), Some(legacy))
            .unwrap()
            .unwrap();

        assert_eq!(got.origin, "https://b.test");
        assert_eq!(got.pairing_id, "b-id");
        assert!(
            vault.saved.lock().unwrap().is_empty(),
            "nothing written over it"
        );
    }
}

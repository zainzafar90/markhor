use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_traits::CredentialVault;
use crate::pair::pair_record::{Pairing, encode};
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
        let Some(mut pairing) = pairing else {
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

        pairing.pairing_id = Pairing::new(String::new(), None).pairing_id;
        vault.save(encode(Some(&pairing))?).map_err(storage)?;

        Ok(Some(pairing))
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
}

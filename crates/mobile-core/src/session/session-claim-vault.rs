use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::encode;
use crate::session::session_core::Session;
use crate::session::session_pairing::storage;

const TRY_AGAIN: &str = "Secure storage is busy. Try again.";

/* `current` is asked after the read: a pairing that ended in between is not restored */
pub(crate) fn prepare_storage(
    vault: &dyn CredentialVault,
    current: &dyn Fn() -> bool,
) -> Result<(), CoreError> {
    let saved = match vault.load() {
        Ok(saved) => saved,
        Err(VaultError::Corrupt { .. }) => {
            tracing::warn!("saved pairing is unreadable; wiping it");
            vault.clear().map_err(storage)?;
            None
        }
        Err(VaultError::Transient { .. }) => {
            return Err(CoreError::Storage {
                transient: true,
                reason: TRY_AGAIN.to_owned(),
            });
        }
    };

    if !current() {
        tracing::info!(class = "stale_generation", "vault preflight was ignored");

        return Ok(());
    }

    let tombstone = encode(None)?;

    vault.save(saved.unwrap_or(tombstone)).map_err(storage)
}

impl Session {
    /* one section with unpair and 401: they cannot land between the read and the save */
    pub(crate) fn prepare_vault(&self, vault: &dyn CredentialVault) -> Result<(), CoreError> {
        let _pairing = self.pairing_lock();
        let seen = self.lock().epoch;

        prepare_storage(vault, &|| self.generation_is(seen))
    }
}

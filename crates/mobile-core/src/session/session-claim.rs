use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_claim::claim;
use crate::pair::pair_link::PairTarget;
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::Session;
use crate::session::session_pairing::storage;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_transport::Transport;

const TRY_AGAIN: &str = "Secure storage is busy. Try again.";

/* prove the vault can hold a record before the one-use code is spent */
pub fn prepare_storage(vault: &dyn CredentialVault) -> Result<(), CoreError> {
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
    let tombstone = encode(None)?;

    vault.save(saved.unwrap_or(tombstone)).map_err(storage)
}

impl Session {
    pub(crate) async fn claim_live(self: &Arc<Self>, target: PairTarget) -> Result<(), CoreError> {
        let _claiming = self
            .claiming
            .try_lock()
            .map_err(|_| CoreError::invalid("A pairing is already in progress."))?;
        let (Some(vault), Some(client)) = (&self.vault, &self.client) else {
            return Err(CoreError::internal("this client cannot pair"));
        };

        prepare_storage(vault.as_ref())?;

        let token = claim(&target, client).await?;
        let pairing = Pairing {
            origin: target.origin,
            token: Some(token.clone()),
        };

        vault.save(encode(Some(&pairing))?).map_err(storage)?;
        self.stop_stream();
        self.lock().forget_server_data();
        crate::cache::cache_snapshot::clear(&self.options.cache_dir)?;
        *self
            .cursor
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;

        let http = HttpTransport::new(client.clone(), pairing.origin.clone(), token);

        self.set_transport(Some(Arc::new(Transport::Http(http))));
        self.lock().pairing = Some(pairing);
        self.set_connection(crate::ffi::ffi_records::ConnectionState::Connecting);
        self.start_stream(false);

        Ok(())
    }
}

#[cfg(test)]
#[path = "session-claim-tests.rs"]
mod tests;

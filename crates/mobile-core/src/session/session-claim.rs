use std::sync::{Arc, PoisonError};

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_claim::{claim, credentials};
use crate::pair::pair_link::PairTarget;
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::Session;
use crate::session::session_pairing::storage;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_scrub::scrub;
use crate::wire::wire_transport::Transport;

const TRY_AGAIN: &str = "Secure storage is busy. Try again.";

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

pub(crate) fn unwiped(error: CoreError) -> CoreError {
    tracing::warn!(class = error.class(), "an earlier wipe is still owed");

    CoreError::Storage {
        transient: true,
        reason: "Could not clear the previous pairing's data on this phone.".to_owned(),
    }
}

fn scrub_all(error: CoreError, secrets: &[String], more: &[&str]) -> CoreError {
    let all: Vec<&str> = secrets
        .iter()
        .map(String::as_str)
        .chain(more.iter().copied())
        .collect();

    scrub(error, &all)
}

impl Session {
    pub(crate) fn adopt(
        self: &Arc<Self>,
        pairing: &Pairing,
        http: HttpTransport,
    ) -> Result<(), CoreError> {
        let vault = self
            .vault
            .as_ref()
            .ok_or_else(|| CoreError::internal("no vault"))?;
        let _pairing = self.pairing_lock();

        if self.wipe_owed() {
            self.pay_wipe().map_err(unwiped)?;
        }

        let _gate = self
            .vault_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        vault.save(encode(Some(pairing))?).map_err(storage)?;
        let epoch =
            self.lock()
                .begin_pairing(Arc::new(Transport::Http(http)), pairing.clone(), true);

        if let Err(error) = self.cache.clear(epoch) {
            tracing::warn!(class = error.class(), "could not clear the cache");
        }

        if let Err(error) = self.chat_cache.clear(epoch) {
            tracing::warn!(class = error.class(), "could not clear the chat cache");
        }

        Ok(())
    }

    pub(crate) async fn claim_live(self: &Arc<Self>, target: PairTarget) -> Result<(), CoreError> {
        let _claiming = self
            .claiming
            .try_lock()
            .map_err(|_| CoreError::invalid("A pairing is already in progress."))?;
        let (Some(vault), Some(client)) = (self.vault.clone(), self.client.clone()) else {
            return Err(CoreError::internal("this client cannot pair"));
        };
        let secrets = credentials(&target);
        let owed = Arc::clone(self);

        self.blocking(move || owed.settle_owed_wipe())
            .await
            .map_err(unwiped)?;
        self.blocking(move || prepare_storage(vault.as_ref()))
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;

        let token = claim(&target, &client)
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;
        let pairing = Pairing {
            origin: target.origin,
            token: Some(token.clone()),
        };
        let http = HttpTransport::new(client, pairing.origin.clone(), token.clone());
        let session = Arc::clone(self);
        let adopted = self
            .blocking(move || session.adopt(&pairing, http))
            .await
            .map_err(|error| scrub_all(error, &secrets, &[&token]));

        adopted?;
        self.set_connection(ConnectionState::Connecting);
        self.start_stream(false);

        Ok(())
    }

    pub(crate) async fn blocking<T, F>(&self, work: F) -> Result<T, CoreError>
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, CoreError> + Send + 'static,
    {
        self.handle
            .spawn_blocking(work)
            .await
            .map_err(|_| CoreError::internal("a blocking task failed"))?
    }
}

#[cfg(test)]
#[path = "session-adopt-tests.rs"]
mod adopt_tests;
#[cfg(test)]
#[path = "session-claim-tests.rs"]
mod tests;

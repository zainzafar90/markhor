use std::sync::{Arc, PoisonError};

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::pair::pair_claim::{claim, credentials};
use crate::pair::pair_link::PairTarget;
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Session, stale_pairing};
use crate::session::session_pairing::storage;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_scrub::scrub;
use crate::wire::wire_transport::Transport;

pub(crate) fn unwiped(error: CoreError) -> CoreError {
    tracing::warn!(class = error.class(), "an earlier wipe is still owed");

    CoreError::Storage {
        transient: true,
        reason: "Could not clear the previous pairing's data on this phone.".to_owned(),
    }
}

/* kept sends were written under this id, so the new pairing takes it */
fn kept_id(pairing: &Pairing, kept: Option<&str>) -> Pairing {
    Pairing {
        pairing_id: kept.map_or_else(|| pairing.pairing_id.clone(), str::to_owned),
        ..pairing.clone()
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
    #[cfg(test)]
    pub(crate) fn adopt(
        self: &Arc<Self>,
        pairing: &Pairing,
        http: HttpTransport,
    ) -> Result<(), CoreError> {
        let seen = self.lock().epoch;
        let found = self.vault_credential();

        self.adopt_from(pairing, http, seen, found.as_deref())
    }

    /* seen and found: read before the request */
    pub(crate) fn adopt_from(
        self: &Arc<Self>,
        pairing: &Pairing,
        http: HttpTransport,
        seen: u64,
        found: Option<&str>,
    ) -> Result<(), CoreError> {
        let vault = self
            .vault
            .as_ref()
            .ok_or_else(|| CoreError::internal("no vault"))?;
        let _pairing = self.pairing_lock();

        /* every claim starts clean, even over a live pairing; the fence closes first */
        let keep = self.keeps_sends_for(pairing);
        let earlier = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone());
        let pairing = &kept_id(pairing, earlier.as_deref().filter(|_| keep));

        if !self.generation_is(seen) || self.vault_credential().as_deref() != found {
            tracing::info!(class = "stale_generation", "a stale claim was ignored");

            return Err(stale_pairing());
        }

        let closed = self.close_admission();
        let cleaned = if keep {
            self.clean_keeping_sends()
        } else {
            self.pay_wipe()
        };

        if let Err(error) = cleaned {
            self.reopen_admission(closed, earlier.as_deref());

            return Err(unwiped(error));
        }

        let _gate = self
            .vault_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        if let Err(error) = vault.save(encode(Some(pairing))?) {
            self.reopen_admission(closed, earlier.as_deref());

            return Err(storage(error));
        }

        let epoch = {
            let mut state = self.lock();
            let epoch = state.begin_pairing(Arc::new(Transport::Http(http)), pairing.clone(), true);

            /* session lock first, outbox second */
            self.outbox.open_for(&pairing.pairing_id);

            epoch
        };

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
        let (owed, prepared) = (Arc::clone(self), Arc::clone(self));

        self.blocking(move || owed.settle_owed_wipe())
            .await
            .map_err(unwiped)?;
        self.blocking(move || prepared.prepare_vault(vault.as_ref()))
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;

        let seen = self.lock().epoch;
        let found = self.vault_credential();
        let token = claim(&target, &client)
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;
        let pairing = Pairing::new(target.origin, Some(token.clone()));
        let http = HttpTransport::new(client, pairing.origin.clone(), token.clone());
        let session = Arc::clone(self);
        let adopted = self
            .blocking(move || session.adopt_from(&pairing, http, seen, found.as_deref()))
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

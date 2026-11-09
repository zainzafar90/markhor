use std::sync::{Arc, PoisonError};

use crate::ffi::ffi_error::CoreError;
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Session, stale_pairing};
use crate::session::session_pairing::storage;
use crate::session::session_pairing_fence::Held;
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

/* the new pairing takes the kept sends' id */
fn kept_id(pairing: &Pairing, kept: Option<&str>) -> Pairing {
    Pairing {
        pairing_id: kept.map_or_else(|| pairing.pairing_id.clone(), str::to_owned),
        ..pairing.clone()
    }
}

pub(crate) fn scrub_all(error: CoreError, secrets: &[String], more: &[&str]) -> CoreError {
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

        self.adopt_from(pairing, http, seen, found.as_deref(), false)
    }

    /* seen and found: read before the request */
    pub(crate) fn adopt_from(
        self: &Arc<Self>,
        pairing: &Pairing,
        http: HttpTransport,
        seen: u64,
        found: Option<&str>,
        same_server: bool,
    ) -> Result<(), CoreError> {
        let vault = self
            .vault
            .as_ref()
            .ok_or_else(|| CoreError::internal("no vault"))?;
        let _pairing = self.pairing_lock();

        /* every claim starts clean; the fence closes first */
        let keep = self.keeps_sends_for(pairing, same_server, found);
        let earlier = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone());
        let pairing = &kept_id(pairing, earlier.as_deref().filter(|_| keep));

        if matches!(self.held(), Some(Held::Busy)) {
            return Err(CoreError::Storage {
                transient: true,
                reason: "The saved pairing could not be read.".to_owned(),
            });
        }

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

        if keep && let Err(error) = self.outbox.rehome(&pairing.pairing_id, &pairing.origin) {
            tracing::warn!(class = error.class(), "could not move kept sends");
        }

        if let Err(error) = self.cache.clear(epoch) {
            tracing::warn!(class = error.class(), "could not clear the cache");
        }

        if let Err(error) = self.chat_cache.clear(epoch) {
            tracing::warn!(class = error.class(), "could not clear the chat cache");
        }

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
#[path = "session-claim-busy-tests.rs"]
mod busy_tests;
#[cfg(test)]
#[path = "session-claim-failed-tests.rs"]
mod failed_tests;
#[cfg(test)]
#[path = "session-claim-tests.rs"]
mod tests;

use std::sync::Arc;

use crate::cache::cache_snapshot;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState, PairPreview};
use crate::ffi::ffi_traits::VaultError;
use crate::pair::pair_link::parse_pair_target;
use crate::pair::pair_record::{Pairing, decode};
use crate::session::session_core::Session;

pub(crate) fn storage(error: VaultError) -> CoreError {
    match error {
        VaultError::Transient { reason } => CoreError::Storage {
            transient: true,
            reason,
        },
        VaultError::Corrupt { reason } => CoreError::Storage {
            transient: false,
            reason,
        },
    }
}

impl Session {
    /* wipe every trace of the server on this phone */
    pub fn forget(&self) -> Result<(), CoreError> {
        let wiped = self.vault.as_ref().map_or(Ok(()), |vault| vault.clear());
        let cache = cache_snapshot::clear(&self.options.cache_dir);

        self.stop_stream();
        *self
            .cursor
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.set_transport(None);
        {
            let mut state = self.lock();

            state.forget_server_data();
            state.pairing = None;
            state.connection = ConnectionState::Unpaired;
            state.revision += 1;
        }
        self.notifier.notify(ChangeScope::Connection);
        self.notifier.notify(ChangeScope::Inbox);

        wiped.map_err(storage)?;

        cache
    }

    /* the server said 401: it revoked this phone */
    pub fn unpaired(&self) {
        if let Err(error) = self.forget() {
            tracing::warn!(%error, "could not clear the vault after a 401");
        }
    }

    /* the saved pairing; a corrupt record is wiped, a busy vault is not */
    pub fn load_pairing(&self) -> Result<Option<Pairing>, CoreError> {
        let Some(vault) = &self.vault else {
            return Ok(None);
        };

        let saved = match vault.load() {
            Ok(saved) => saved,
            Err(VaultError::Corrupt { .. }) => {
                vault.clear().map_err(storage)?;
                None
            }
            Err(error) => return Err(storage(error)),
        };
        let Some(saved) = saved else {
            return Ok(None);
        };

        match decode(&saved) {
            Ok(pairing) => Ok(pairing.filter(|each| each.token.is_some())),
            Err(error) => {
                vault.clear().map_err(storage)?;
                tracing::warn!(%error, "wiped an unreadable pairing");
                Ok(None)
            }
        }
    }
}

impl Session {
    pub fn preview(&self, link: &str) -> Result<PairPreview, CoreError> {
        let target = parse_pair_target(link, self.options.allow_loopback_http)?;

        Ok(PairPreview {
            host: host_of(&target.url),
            origin: target.origin,
            carries_credential: target.carries_credential,
        })
    }

    pub async fn claim(self: &Arc<Self>, link: &str) -> Result<(), CoreError> {
        let target = parse_pair_target(link, self.options.allow_loopback_http)?;

        if !target.carries_credential {
            return Err(CoreError::invalid(
                "Paste a pairing link containing #pair= or #token=.",
            ));
        }

        if self.demo {
            self.enter_demo()?;
            self.notifier.notify(ChangeScope::Connection);

            return self.refresh_all().await;
        }

        self.claim_live(target).await
    }
}

fn host_of(url: &url::Url) -> String {
    let host = url.host_str().unwrap_or_default();

    url.port()
        .map_or_else(|| host.to_owned(), |port| format!("{host}:{port}"))
}

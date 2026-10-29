use std::sync::{Arc, PoisonError};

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
    fn forget_state(&self) -> u64 {
        self.stop_stream();
        *self.cursor.lock().unwrap_or_else(PoisonError::into_inner) = None;

        let epoch = self.install(None);
        {
            let mut state = self.lock();

            state.forget_server_data();
            state.pairing = None;
            state.connection = ConnectionState::Unpaired;
            state.revision += 1;
        }
        self.notifier.notify(ChangeScope::Connection);
        self.notifier.notify(ChangeScope::Inbox);

        epoch
    }

    fn wipe_storage(&self, epoch: u64) -> Result<(), CoreError> {
        let _gate = self
            .vault_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        if self.lock().epoch != epoch {
            return Ok(());
        }

        let wiped = self.vault.as_ref().map_or(Ok(()), |vault| vault.clear());
        let cache = self.cache.clear(epoch);

        wiped.map_err(storage)?;

        cache
    }

    pub fn forget(&self) -> Result<(), CoreError> {
        let epoch = self.forget_state();

        self.wipe_storage(epoch)
    }

    pub fn unpaired(self: &Arc<Self>) {
        let epoch = self.forget_state();
        let session = Arc::clone(self);

        self.handle.spawn_blocking(move || {
            if let Err(error) = session.wipe_storage(epoch) {
                tracing::warn!(class = error.class(), "could not clear storage after a 401");
            }
        });
    }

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
                tracing::warn!(class = error.class(), "wiped an unreadable pairing");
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

use std::sync::{Arc, PoisonError};

use crate::chat::chat_wipe::retry_once;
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
    fn forget_state_if(&self, only_epoch: Option<u64>) -> Option<(u64, Result<(), CoreError>)> {
        let epoch = {
            let mut state = self.lock();

            if only_epoch.is_some_and(|epoch| state.epoch != epoch) {
                return None;
            }

            let epoch = state.begin_generation(None);

            state.pairing_gen += 1;

            state.cursor = None;
            state.forget_server_data();
            state.pairing = None;
            state.connection = ConnectionState::Unpaired;
            state.revision += 1;

            epoch
        };

        let wiped = self.wipe_user_data();

        self.notifier.notify(ChangeScope::Connection);
        self.notifier.notify(ChangeScope::Inbox);

        Some((epoch, wiped))
    }

    pub(crate) fn wipe_storage(&self, epoch: u64) -> Result<(), CoreError> {
        let _gate = self
            .vault_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        if self.lock().epoch != epoch {
            return Ok(());
        }

        let wiped = self.vault.as_ref().map_or(Ok(()), |vault| vault.clear());
        let cache = self.cache.clear(epoch);
        let chats = self.chat_cache.clear(epoch);

        wiped.map_err(storage)?;
        chats?;

        cache
    }

    pub fn forget(&self) -> Result<(), CoreError> {
        match self.forget_state_if(None) {
            Some((epoch, wiped)) => {
                let stored = retry_once("storage", || self.wipe_storage(epoch));
                let result = wiped.and(stored);

                self.wiped(result.is_ok());

                result
            }
            None => Ok(()),
        }
    }

    pub fn unpaired_if(self: &Arc<Self>, epoch: u64) -> bool {
        let Some((new_epoch, wiped)) = self.forget_state_if(Some(epoch)) else {
            return false;
        };
        let session = Arc::clone(self);

        if let Err(error) = &wiped {
            tracing::warn!(
                class = error.class(),
                "could not clear user data after a 401"
            );
        }

        self.handle.spawn_blocking(move || {
            let stored = retry_once("storage", || session.wipe_storage(new_epoch));

            if let Err(error) = &stored {
                tracing::warn!(class = error.class(), "could not clear storage after a 401");
            }

            session.wiped(wiped.is_ok() && stored.is_ok());
        });

        true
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
                "Paste a pairing link containing #pair=.",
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

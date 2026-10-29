use std::sync::atomic::Ordering;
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
    /* Err: an explicit unpair whose owed wipe cannot be recorded keeps the pairing */
    fn drop_pairing(&self, only_epoch: Option<u64>) -> Option<Result<(), CoreError>> {
        let mut state = self.lock();

        if only_epoch.is_some_and(|epoch| state.epoch != epoch) {
            return None;
        }

        if let Err(error) = self.owe_wipe() {
            if only_epoch.is_none() {
                return Some(Err(error));
            }

            /* a 401 must still drop the token; the claim wipes first anyway */
            tracing::warn!(class = error.class(), "could not record the owed wipe");
            self.owed_in_memory.store(true, Ordering::SeqCst);
        }

        state.begin_generation(None);
        state.pairing_gen += 1;
        state.cursor = None;
        state.forget_server_data();
        state.pairing = None;
        state.connection = ConnectionState::Unpaired;
        state.revision += 1;

        Some(Ok(()))
    }

    fn unpair(&self, only_epoch: Option<u64>) -> Option<Result<(), CoreError>> {
        let _pairing = self.pairing_lock();

        if let Err(error) = self.drop_pairing(only_epoch)? {
            return Some(Err(error));
        }

        let paid = self.pay_wipe();

        self.notifier.notify(ChangeScope::Connection);
        self.notifier.notify(ChangeScope::Inbox);

        Some(paid)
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
        self.unpair(None).unwrap_or(Ok(()))
    }

    pub fn unpaired_if(&self, epoch: u64) -> bool {
        match self.unpair(Some(epoch)) {
            None => false,
            Some(paid) => {
                if let Err(error) = paid {
                    tracing::warn!(
                        class = error.class(),
                        "could not clear user data after a 401"
                    );
                }

                true
            }
        }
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
            Ok(pairing) => {
                self.with_id(vault.as_ref(), pairing.filter(|each| each.token.is_some()))
            }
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

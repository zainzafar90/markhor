use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState, PairPreview};
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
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
    /* Err: unrecordable owed wipe keeps the pairing */
    fn drop_pairing(&self, only_epoch: Option<u64>) -> Option<Result<(), CoreError>> {
        let mut state = self.lock();

        if only_epoch.is_some_and(|epoch| state.epoch != epoch) {
            return None;
        }

        if let Err(error) = self.owe_wipe() {
            if only_epoch.is_none() {
                return Some(Err(error));
            }

            /* a 401 must still drop the token */
            tracing::warn!(class = error.class(), "could not record the owed wipe");
            self.owed_in_memory.store(true, Ordering::SeqCst);
        }

        state.begin_generation(None);
        state.pairing_gen += 1;
        self.outbox.close();
        state.cursor = None;
        state.forget_server_data();
        state.pairing = None;
        state.connection = ConnectionState::Unpaired;
        state.revision += 1;

        Some(Ok(()))
    }

    fn unpair(&self, only_epoch: Option<u64>) -> Option<Result<(), CoreError>> {
        let _pairing = self.pairing_lock();

        self.unpair_locked(only_epoch)
    }

    /* inside the pairing lock; stale does nothing */
    pub(crate) fn unpair_locked(&self, only_epoch: Option<u64>) -> Option<Result<(), CoreError>> {
        if let Some(epoch) = only_epoch {
            if !self.generation_is(epoch) {
                tracing::info!(class = "stale_generation", "a late 401 was ignored");

                return None;
            }

            if !self.may_wipe_after_401() {
                return None;
            }
        }

        if let Err(error) = self.drop_pairing(only_epoch)? {
            return Some(Err(error));
        }

        let paid = self.pay_wipe();

        self.notifier.notify(ChangeScope::Connection);
        self.notifier.notify(ChangeScope::Inbox);

        Some(paid)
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

    #[cfg(test)]
    pub fn load_pairing(&self) -> Result<Option<Pairing>, CoreError> {
        let _pairing = self.pairing_lock();

        self.load_locked()
    }

    /* call inside the pairing lock */
    pub(crate) fn load_locked(&self) -> Result<Option<Pairing>, CoreError> {
        let Some(vault) = &self.vault else {
            return Ok(None);
        };

        /* no token adoption while the wipe is owed */
        if self.wipe_owed() {
            self.settle_owed_locked()
                .map_err(crate::session::session_claim::unwiped)?;
        }

        let saved = match vault.load() {
            Ok(saved) => saved,
            Err(VaultError::Corrupt { .. }) => {
                self.drop_unreadable(vault.as_ref())?;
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
                tracing::warn!(class = error.class(), "the saved pairing is unreadable");
                self.drop_unreadable(vault.as_ref())?;
                Ok(None)
            }
        }
    }

    fn drop_unreadable(&self, vault: &dyn CredentialVault) -> Result<(), CoreError> {
        if self.keeps_unreadable.load(Ordering::SeqCst) {
            return Ok(());
        }

        vault.clear().map_err(storage)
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

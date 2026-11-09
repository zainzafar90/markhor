use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_traits::VaultError;
use crate::pair::pair_record::{Pairing, decode};
use crate::session::session_core::Session;

pub(crate) enum SavedPairing {
    Found(Pairing),
    Missing,
    Busy,
    Unreadable,
}

/* what the shared vault holds right now */
pub(crate) enum Held {
    Saved(Pairing),
    Nothing,
    Unreadable,
    Busy,
}

impl Session {
    /* none: this client has no vault (demo) */
    pub(crate) fn held(&self) -> Option<Held> {
        let vault = self.vault.as_ref()?;

        Some(match vault.load() {
            Ok(None) => Held::Nothing,
            Ok(Some(saved)) => match decode(&saved) {
                Ok(Some(pairing)) => Held::Saved(pairing),
                Ok(None) => Held::Nothing,
                Err(_) => Held::Unreadable,
            },
            Err(VaultError::Corrupt { .. }) => Held::Unreadable,
            Err(VaultError::Transient { .. }) => Held::Busy,
        })
    }

    pub fn saved_pairing_id(&self) -> Option<String> {
        match self.held() {
            Some(Held::Saved(saved)) => Some(saved.pairing_id),
            Some(_) => None,
            None => self
                .lock()
                .pairing
                .as_ref()
                .map(|each| each.pairing_id.clone()),
        }
    }

    pub(crate) fn saved_pairing(&self) -> Option<Pairing> {
        match self.saved_state() {
            SavedPairing::Found(pairing) => Some(pairing),
            SavedPairing::Missing | SavedPairing::Busy | SavedPairing::Unreadable => None,
        }
    }

    /* busy says nothing about the pairing */
    pub(crate) fn saved_state(&self) -> SavedPairing {
        match self.held() {
            Some(Held::Saved(saved)) => SavedPairing::Found(saved),
            Some(Held::Busy) => SavedPairing::Busy,
            Some(Held::Nothing) => SavedPairing::Missing,
            Some(Held::Unreadable) => SavedPairing::Unreadable,
            None => self
                .lock()
                .pairing
                .clone()
                .map_or(SavedPairing::Missing, SavedPairing::Found),
        }
    }

    pub(crate) fn is_unreadable(&self) -> bool {
        matches!(self.saved_state(), SavedPairing::Unreadable)
    }

    /* call inside the pairing lock */
    pub(crate) fn pairing_is_current(&self, id: &str) -> bool {
        self.saved_pairing_id().is_some_and(|saved| saved == id)
    }

    pub(crate) fn vault_credential(&self) -> Option<String> {
        match self.held() {
            Some(Held::Saved(saved)) => Some(saved.credential_id),
            _ => None,
        }
    }

    /* busy is an error, never a missing credential */
    pub(crate) fn credential_read(&self) -> Result<Option<String>, CoreError> {
        match self.held() {
            Some(Held::Busy) => Err(CoreError::Storage {
                transient: true,
                reason: "The saved pairing could not be read.".to_owned(),
            }),
            Some(Held::Saved(saved)) => Ok(Some(saved.credential_id)),
            _ => Ok(None),
        }
    }

    /* pairing lock; wipe only on credential match */
    pub(crate) fn may_wipe_after_401(&self) -> bool {
        let ours = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.credential_id.clone());

        match self.held() {
            None => true,
            Some(Held::Saved(saved)) => ours.is_some_and(|each| each == saved.credential_id),
            Some(Held::Nothing | Held::Unreadable | Held::Busy) => false,
        }
    }
}

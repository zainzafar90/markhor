use crate::ffi::ffi_traits::VaultError;
use crate::pair::pair_record::decode;
use crate::session::session_core::Session;

/* what the shared vault holds right now */
pub(crate) enum Held {
    Id(String),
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
                Ok(Some(pairing)) => Held::Id(pairing.pairing_id),
                Ok(None) => Held::Nothing,
                Err(_) => Held::Unreadable,
            },
            Err(VaultError::Corrupt { .. }) => Held::Unreadable,
            Err(VaultError::Transient { .. }) => Held::Busy,
        })
    }

    pub fn saved_pairing_id(&self) -> Option<String> {
        match self.held() {
            Some(Held::Id(id)) => Some(id),
            Some(_) => None,
            None => self
                .lock()
                .pairing
                .as_ref()
                .map(|each| each.pairing_id.clone()),
        }
    }

    /* call inside the pairing lock; only a proven match counts */
    pub(crate) fn pairing_is_current(&self, id: &str) -> bool {
        self.saved_pairing_id().is_some_and(|saved| saved == id)
    }

    /* inside the pairing lock; wiping where the vault holds no pairing hits nobody */
    pub(crate) fn may_wipe_after_401(&self) -> bool {
        let ours = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone());

        match self.held() {
            None | Some(Held::Nothing | Held::Unreadable) => true,
            Some(Held::Id(id)) => ours.is_some_and(|each| each == id),
            Some(Held::Busy) => false,
        }
    }
}

/* Derived from Zeron (MIT, © 2026 Wing) */
use crate::ffi::ffi_records::ChangeScope;

/* native hops to its main thread, then pulls a snapshot */
#[uniffi::export(with_foreign)]
pub trait ClientListener: Send + Sync {
    fn on_change(&self, scope: ChangeScope);
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum VaultError {
    /* busy or locked; a retry may work, never wipe */
    #[error("secure storage is busy: {reason}")]
    Transient { reason: String },
    /* unreadable for good; the core wipes it */
    #[error("secure storage is corrupt: {reason}")]
    Corrupt { reason: String },
}

impl From<uniffi::UnexpectedUniFFICallbackError> for VaultError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Transient {
            reason: error.reason,
        }
    }
}

/* Keychain or Keystore; the record is opaque text */
#[uniffi::export(with_foreign)]
pub trait CredentialVault: Send + Sync {
    fn load(&self) -> Result<Option<String>, VaultError>;
    fn save(&self, record: String) -> Result<(), VaultError>;
    fn clear(&self) -> Result<(), VaultError>;
}

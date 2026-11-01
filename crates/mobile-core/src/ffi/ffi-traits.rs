/* Derived from Zeron (MIT, © 2026 Wing) */
use crate::ffi::ffi_records::ChangeScope;

#[uniffi::export(with_foreign)]
pub trait ClientListener: Send + Sync {
    fn on_change(&self, scope: ChangeScope);
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum VaultError {
    #[error("secure storage is busy: {reason}")]
    Transient { reason: String },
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

#[uniffi::export(with_foreign)]
pub trait CredentialVault: Send + Sync {
    fn load(&self) -> Result<Option<String>, VaultError>;
    fn save(&self, record: String) -> Result<(), VaultError>;
    fn clear(&self) -> Result<(), VaultError>;
}

#[uniffi::export(with_foreign)]
pub trait VaultFactory: Send + Sync {
    fn vault(&self, slot: String) -> std::sync::Arc<dyn CredentialVault>;
}

#[uniffi::export(with_foreign)]
pub trait ChatListener: Send + Sync {
    fn on_chat_change(&self, changes: crate::ffi::ffi_records_chat::ChatChangeSet);
}

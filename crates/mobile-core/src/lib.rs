/* Derived from Zeron (MIT, © 2026 Wing) */
uniffi::setup_scaffolding!("markhor_core");

mod cache;
mod chat;
mod demo;
mod ffi;
mod inbox;
mod newchat;
mod pair;
mod rich;
mod session;
mod stream;
mod usage;
mod wire;

pub use chat::chat_handle::ChatHandle;
pub use chat::chat_notifier::ChatSubscription;
pub use ffi::ffi_client::MarkhorClient;
pub use ffi::ffi_error::CoreError;
pub use ffi::ffi_records::{AgentKind, ChangeScope, ClientConfig, ConnectionState};
pub use ffi::ffi_records_chat::*;
pub use ffi::ffi_records_composer::*;
pub use ffi::ffi_records_inbox::CardStatus;
pub use ffi::ffi_records_newchat::*;
pub use ffi::ffi_records_settings::*;
pub use ffi::ffi_traits::{ChatListener, ClientListener, CredentialVault, VaultError};
pub use rich::rich_model::*;

#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_the_package_version() {
        assert_eq!(core_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn error_names_its_reason() {
        let error = CoreError::Internal {
            reason: "boom".into(),
        };

        assert_eq!(
            error.to_string(),
            "internal error: {reason}".replace("{reason}", "boom")
        );
    }
}

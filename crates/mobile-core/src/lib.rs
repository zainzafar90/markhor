/* Derived from Zeron (MIT, © 2026 Wing) */
uniffi::setup_scaffolding!("markhor_core");

#[path = "artifacts/artifacts-module.rs"]
mod artifacts;
#[path = "cache/cache-module.rs"]
mod cache;
#[path = "chat/chat-module.rs"]
mod chat;
#[path = "codecolour/codecolour-module.rs"]
mod codecolour;
#[path = "demo/demo-module.rs"]
mod demo;
#[path = "diff/diff-module.rs"]
mod diff;
#[path = "ffi/ffi-module.rs"]
mod ffi;
#[path = "files/files-module.rs"]
mod files;
#[path = "fleet/fleet-module.rs"]
mod fleet;
#[path = "gallery/gallery-module.rs"]
mod gallery;
#[path = "inbox/inbox-module.rs"]
mod inbox;
#[path = "newchat/newchat-module.rs"]
mod newchat;
#[path = "pages/pages-module.rs"]
mod pages;
#[path = "pair/pair-module.rs"]
mod pair;
#[path = "pullrequest/pullrequest-module.rs"]
mod pullrequest;
#[path = "rich/rich-module.rs"]
mod rich;
#[path = "session/session-module.rs"]
mod session;
#[path = "show/show-module.rs"]
mod show;
#[path = "stream/stream-module.rs"]
mod stream;
#[path = "usage/usage-module.rs"]
mod usage;
#[path = "wire/wire-module.rs"]
mod wire;

pub use artifacts::artifacts_list::ArtifactEntry;
pub use chat::chat_handle::ChatHandle;
pub use chat::chat_notifier::ChatSubscription;
pub use codecolour::codecolour_kind::{CodeKind, CodeSpan};
pub use diff::diff_lines::{DiffLine, DiffLineKind};
pub use diff::diff_view::{DiffFileState, DiffFileView, DiffPatchView, DiffView};
pub use ffi::ffi_client::MarkhorClient;
pub use ffi::ffi_error::CoreError;
pub use ffi::ffi_fleet::MarkhorFleet;
pub use ffi::ffi_records::{
    AgentKind, ChangeScope, ClientConfig, ConnectionState, PairOutcome, ServerSummary,
};
pub use ffi::ffi_records_chat::*;
pub use ffi::ffi_records_composer::*;
pub use ffi::ffi_records_inbox::CardStatus;
pub use ffi::ffi_records_newchat::*;
pub use ffi::ffi_records_settings::*;
pub use ffi::ffi_records_shared_settings::{IdleMode, ShelfServerSetting};
pub use ffi::ffi_records_shelf::ShelfRule;
pub use ffi::ffi_records_show::*;
pub use ffi::ffi_records_step::*;
pub use ffi::ffi_traits::{
    ChatListener, ClientListener, CredentialVault, VaultError, VaultFactory,
};
pub use files::files_view::{FileBody, FileEntry, FileView, FolderView};
pub use gallery::gallery_item::{GalleryItem, GalleryOpening, GallerySource};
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

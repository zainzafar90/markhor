#[path = "mobile-app.rs"]
pub mod app;
#[path = "pair-claim.rs"]
pub mod claim;
#[path = "mobile-commands.rs"]
pub mod commands;
#[path = "mobile-external.rs"]
pub mod external;
#[path = "haptic-feedback.rs"]
pub mod haptic;
#[cfg(target_vendor = "apple")]
#[path = "pair-keychain.rs"]
pub mod keychain;
#[cfg(target_os = "android")]
#[path = "pair-keystore.rs"]
pub mod keychain;
#[cfg(not(any(target_vendor = "apple", target_os = "android")))]
#[path = "pair-storage-unavailable.rs"]
pub mod keychain;
#[path = "pair-link.rs"]
pub mod link;
#[path = "mobile-policy.rs"]
pub mod policy;
#[path = "pair-record.rs"]
pub mod record;
#[path = "mobile-state.rs"]
pub mod state;
#[cfg(all(test, target_vendor = "apple"))]
#[path = "pair-storage-unavailable.rs"]
mod unavailable;
#[cfg(any(target_os = "android", test))]
#[path = "pair-vault-recovery.rs"]
pub mod vault;
#[path = "mobile-website-data.rs"]
pub mod website_data;
#[path = "mobile-window.rs"]
pub mod window;

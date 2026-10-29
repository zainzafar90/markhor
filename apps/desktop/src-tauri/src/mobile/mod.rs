#[path = "mobile-app.rs"]
pub mod app;
#[path = "pair-claim.rs"]
pub mod claim;
#[path = "mobile-commands.rs"]
pub mod commands;
#[path = "haptic-feedback.rs"]
pub mod haptic;
#[cfg(target_vendor = "apple")]
#[path = "pair-keychain.rs"]
pub mod keychain;
#[cfg(not(target_vendor = "apple"))]
#[path = "pair-storage-unavailable.rs"]
pub mod keychain;
#[path = "pair-link.rs"]
pub mod link;
#[path = "mobile-policy.rs"]
pub mod policy;
#[path = "mobile-state.rs"]
pub mod state;
#[cfg(all(test, target_vendor = "apple"))]
#[path = "pair-storage-unavailable.rs"]
mod unavailable;
#[path = "mobile-window.rs"]
pub mod window;

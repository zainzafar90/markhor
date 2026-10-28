#[path = "account-add.rs"]
mod add;
#[path = "account-change.rs"]
mod change;
#[path = "account-chat-counts.rs"]
pub mod chat_counts;
#[cfg(test)]
#[path = "account-chat-counts-tests.rs"]
mod chat_counts_tests;
#[path = "account-folder.rs"]
pub mod folder;
#[path = "account-label.rs"]
pub mod label;
#[path = "account-login.rs"]
pub mod login;
#[path = "account-run-signed-out.rs"]
mod run_signed_out;
#[path = "account-service.rs"]
pub mod service;
#[path = "account-spawn.rs"]
pub mod spawn;
#[path = "account-status.rs"]
pub mod status;
#[path = "account-store.rs"]
pub mod store;

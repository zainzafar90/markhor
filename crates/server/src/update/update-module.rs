#[path = "update-asset.rs"]
pub mod asset;
#[path = "update-attempt.rs"]
mod attempt;
#[path = "update-check.rs"]
mod check;
#[path = "update-download.rs"]
pub(crate) mod download;
#[path = "update-install.rs"]
mod install;
#[path = "update-launch.rs"]
mod launch;
#[path = "update-schedule.rs"]
pub mod schedule;
#[path = "update-service.rs"]
pub mod service;
#[path = "update-source.rs"]
pub mod source;
#[path = "update-state.rs"]
pub mod state;
#[path = "update-version.rs"]
pub mod version;

#[cfg(test)]
#[path = "update-service-tests.rs"]
mod service_tests;

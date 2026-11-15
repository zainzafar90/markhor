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
#[path = "update-install-failure.rs"]
mod install_failure;
#[path = "update-install-outcome.rs"]
mod install_outcome;
#[path = "update-launch.rs"]
mod launch;
#[path = "update-rollback-destinations.rs"]
mod rollback_destinations;
#[path = "update-rollback-keep.rs"]
mod rollback_keep;
#[path = "update-rollback-restore.rs"]
pub mod rollback_restore;
#[path = "update-rollback-space.rs"]
mod rollback_space;
#[path = "update-schedule.rs"]
pub mod schedule;
#[path = "update-service.rs"]
pub mod service;
#[path = "update-signing.rs"]
pub mod signing;
#[path = "update-source.rs"]
pub mod source;
#[path = "update-state.rs"]
pub mod state;
#[path = "update-version.rs"]
pub mod version;

#[cfg(test)]
#[path = "update-fake-releases.rs"]
mod fake_releases;
#[cfg(test)]
#[path = "update-rollback-once-tests.rs"]
mod rollback_once_tests;
#[cfg(test)]
#[path = "update-rollback-recovery-tests.rs"]
mod rollback_recovery_tests;
#[cfg(test)]
#[path = "update-rollback-settle-tests.rs"]
mod rollback_settle_tests;
#[cfg(test)]
#[path = "update-rollback-tests.rs"]
mod rollback_tests;
#[cfg(test)]
#[path = "update-service-tests.rs"]
mod service_tests;
#[cfg(test)]
#[path = "update-signing-tests.rs"]
mod signing_tests;

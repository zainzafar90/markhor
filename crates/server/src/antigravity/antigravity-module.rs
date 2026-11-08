#[path = "antigravity-callback.rs"]
mod callback;
#[path = "antigravity-config.rs"]
pub mod config;
#[path = "antigravity-error.rs"]
pub mod error;
#[path = "antigravity-fetch.rs"]
mod fetch;
#[path = "antigravity-install.rs"]
pub mod install;
#[path = "antigravity-jobs.rs"]
mod jobs;
#[path = "antigravity-layout.rs"]
pub mod layout;
#[path = "antigravity-pin.rs"]
pub mod pin;
#[path = "antigravity-service.rs"]
pub mod service;
#[path = "antigravity-spec.rs"]
pub mod spec;
#[path = "antigravity-start.rs"]
pub mod start;
#[path = "antigravity-state.rs"]
mod state;
#[path = "antigravity-unzip.rs"]
mod unzip;

#[cfg(test)]
#[path = "antigravity-complete-tests.rs"]
mod complete_tests;
#[cfg(test)]
#[path = "antigravity-install-refusal-tests.rs"]
mod install_refusal_tests;
#[cfg(test)]
#[path = "antigravity-service-rig.rs"]
mod service_rig;
#[cfg(test)]
#[path = "antigravity-service-tests.rs"]
mod service_tests;
#[cfg(test)]
#[path = "antigravity-test-kit.rs"]
mod test_kit;

#[path = "script-leftover.rs"]
pub mod leftover;
#[path = "script-output.rs"]
pub mod output;
#[path = "script-process.rs"]
pub mod process;
#[path = "script-project.rs"]
pub mod project;
#[path = "script-rules.rs"]
pub mod rules;
#[path = "script-run-row.rs"]
pub mod run_row;
#[path = "script-runner.rs"]
pub mod runner;
#[path = "script-start.rs"]
pub mod start;
#[path = "script-start-manual.rs"]
pub mod start_manual;
#[path = "script-store.rs"]
pub mod store;
#[path = "script-watch.rs"]
mod watch;

#[cfg(test)]
#[path = "script-recovery-tests.rs"]
mod recovery_tests;
#[cfg(test)]
#[path = "script-setup-tests.rs"]
mod setup_tests;
#[cfg(test)]
#[path = "script-start-tests.rs"]
mod start_tests;
#[cfg(test)]
#[path = "script-test-store.rs"]
mod test_store;

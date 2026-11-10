#[path = "remote-argv.rs"]
pub mod argv;
#[path = "remote-error.rs"]
pub mod error;
#[path = "remote-host.rs"]
pub mod host;
#[path = "remote-run.rs"]
pub mod run;
#[path = "remote-status.rs"]
pub mod status;
#[cfg(test)]
#[path = "remote-tests.rs"]
mod tests;

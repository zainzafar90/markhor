#[path = "tailnet-cli.rs"]
pub mod cli;
#[path = "tailnet-serve-config.rs"]
pub mod serve_config;
#[path = "tailnet-service.rs"]
pub mod service;
#[path = "tailnet-state.rs"]
pub mod state;
#[cfg(test)]
#[path = "tailnet-tests.rs"]
mod tests;

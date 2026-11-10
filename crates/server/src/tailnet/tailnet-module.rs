#[path = "tailnet-app.rs"]
pub mod app;
#[path = "tailnet-cli.rs"]
pub mod cli;
#[path = "tailnet-fd-gate.rs"]
pub mod fd_gate;
#[path = "tailnet-loopback.rs"]
pub mod loopback;
#[cfg(test)]
#[path = "tailnet-loopback-tests.rs"]
mod loopback_tests;
#[path = "tailnet-serve-config.rs"]
pub mod serve_config;
#[path = "tailnet-service.rs"]
pub mod service;
#[path = "tailnet-state.rs"]
pub mod state;
#[path = "tailnet-switch.rs"]
pub mod switch;
#[cfg(test)]
#[path = "tailnet-switch-tests.rs"]
mod switch_tests;
#[cfg(test)]
#[path = "tailnet-tests.rs"]
mod tests;

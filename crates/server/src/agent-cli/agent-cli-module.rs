#[path = "agent-cli-account-sign-in.rs"]
pub mod account_sign_in;
#[path = "agent-cli-busy.rs"]
mod busy;
#[path = "agent-cli-cache.rs"]
mod cache;
#[path = "agent-cli-config.rs"]
pub mod config;
#[path = "agent-cli-escapes.rs"]
pub mod escapes;
#[path = "agent-cli-find.rs"]
pub mod find;
#[path = "agent-cli-hold.rs"]
pub mod hold;
#[path = "agent-cli-latest.rs"]
pub mod latest;
#[path = "agent-cli-latest-list.rs"]
mod latest_list;
#[path = "agent-cli-latest-fetch.rs"]
mod latest_fetch;
#[path = "agent-cli-parse.rs"]
pub mod parse;
#[path = "agent-cli-pi-providers.rs"]
mod pi_providers;
#[path = "agent-cli-probe.rs"]
mod probe;
#[path = "agent-cli-run.rs"]
mod run;
#[path = "agent-cli-sign-in.rs"]
mod sign_in;
#[path = "agent-cli-spec.rs"]
pub mod spec;
#[path = "agent-cli-state.rs"]
pub mod state;
#[path = "agent-cli-update-brew.rs"]
mod update_brew;
#[path = "agent-cli-update-outcome.rs"]
mod update_outcome;
#[path = "agent-cli-update-plan.rs"]
mod update_plan;
#[path = "agent-cli-update-run.rs"]
mod update_run;
#[path = "agent-cli-update-saved.rs"]
mod update_saved;
#[path = "agent-cli-update-start.rs"]
pub mod update_start;
#[path = "agent-cli-update-state.rs"]
mod update_state;
#[path = "agent-cli-update-stop.rs"]
pub mod update_stop;
#[path = "agent-cli-update-tail.rs"]
mod update_tail;
#[path = "agent-cli-watch.rs"]
mod watch;

#[cfg(test)]
#[path = "agent-cli-test-rig.rs"]
mod test_rig;

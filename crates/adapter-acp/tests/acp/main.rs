#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "agent-capabilities.rs"]
mod agent_capabilities;
#[path = "config-update.rs"]
mod config_update;
#[path = "fake-acp.rs"]
mod fake_acp;
#[path = "acp-launch.rs"]
mod launch;
#[path = "model-config.rs"]
mod model_config;
#[path = "acp-model-list.rs"]
mod model_list;
#[path = "permission-modes.rs"]
mod permission_modes;
#[path = "permission-world.rs"]
mod permission_world;
#[path = "acp-permissions.rs"]
mod permissions;
#[path = "acp-protocol.rs"]
mod protocol;
#[path = "acp-resume.rs"]
mod resume;
#[path = "session-modes.rs"]
mod session_modes;
#[path = "setup-debt.rs"]
mod setup_debt;
#[path = "sign-in.rs"]
mod sign_in;
#[path = "acp-stop.rs"]
mod stop;
#[path = "tool-budget.rs"]
mod tool_budget;
#[path = "acp-turn.rs"]
mod turn;
#[path = "turn-guards.rs"]
mod turn_guards;
#[path = "turn-options.rs"]
mod turn_options;
#[path = "warm-turns.rs"]
mod warm_turns;

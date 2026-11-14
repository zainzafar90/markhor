use markhor_contract::agent_home::process_home_env;
use markhor_contract::agent_mcp::{ORIGIN_VAR, TurnSpawn};
use markhor_contract::harness::Harness;
use tokio::process::Command;

use crate::mcp_config::{McpConfigFile, mcp_args};

/* default spawn changes neither argv nor env */
pub fn apply_spawn(command: &mut Command, spawn: &TurnSpawn, config: Option<&McpConfigFile>) {
    if let Some(origin) = &spawn.origin {
        command.env(ORIGIN_VAR, origin);
    }

    if let Some((var, value)) = process_home_env(Harness::Claude, spawn.config_dir.as_deref()) {
        command.env(var, value);
    }

    command.envs(spawn.env.pairs());

    if let (Some(config), Some(attach)) = (config, &spawn.mcp) {
        command.args(mcp_args(&config.path(), attach));
    }
}

#[cfg(test)]
#[path = "spawn-extras-tests.rs"]
pub(crate) mod tests;

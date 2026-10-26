use tokio::process::Command;
use zenro_contract::account::config_env_var;
use zenro_contract::agent_mcp::{ORIGIN_VAR, TurnSpawn};
use zenro_contract::harness::Harness;

use crate::mcp_config::{McpConfigFile, mcp_args};

/* nothing here when the spawn is the default: same argv, same env */
pub fn apply_spawn(command: &mut Command, spawn: &TurnSpawn, config: Option<&McpConfigFile>) {
    if let Some(origin) = &spawn.origin {
        command.env(ORIGIN_VAR, origin);
    }

    if let (Some(dir), Some(var)) = (&spawn.config_dir, config_env_var(Harness::Claude)) {
        command.env(var, dir);
    }

    if let (Some(config), Some(attach)) = (config, &spawn.mcp) {
        command.args(mcp_args(&config.path(), attach));
    }
}

#[cfg(test)]
#[path = "spawn-extras-tests.rs"]
mod tests;

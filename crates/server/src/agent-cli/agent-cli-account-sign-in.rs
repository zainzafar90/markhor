use std::path::Path;

use zenro_contract::account::config_env_var;

use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::find::{Located, locate_blocking};
use crate::agent_cli::parse::SignIn;
use crate::agent_cli::sign_in::check_sign_in_with;
use crate::agent_cli::spec::CliSpec;

/* the CLI's own status command, pointed at one account's folder */
pub async fn account_sign_in(spec: &CliSpec, config: &AgentCliConfig, folder: &Path) -> SignIn {
    let Some(var) = config_env_var(spec.harness) else {
        return SignIn::unknown();
    };

    match locate_blocking(spec, config).await {
        Ok(Located::OnPath(binary)) => {
            check_sign_in_with(spec, config, &binary, &[(var, folder)]).await
        }
        Ok(_) => SignIn::unknown(),
        Err(error) => {
            tracing::warn!(harness = spec.binary, %error, "account status could not locate the cli");

            SignIn::unknown()
        }
    }
}

#[cfg(test)]
#[path = "agent-cli-account-sign-in-tests.rs"]
mod tests;

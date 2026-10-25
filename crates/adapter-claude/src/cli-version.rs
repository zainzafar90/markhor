use std::path::Path;
use std::time::Duration;

use zenro_contract::adapter::AdapterError;
use zenro_contract::agent_version::{AgentVersion, binary_version, upgrade_message};

/* assumed oldest line taking our flags */
const MINIMUM_CLI: AgentVersion = AgentVersion::new(2, 1, 0);
const VERSION_DEADLINE: Duration = Duration::from_secs(5);

/* an unreadable version is not proof of age */
pub fn refuse_old_cli(binary: &Path) -> Result<(), AdapterError> {
    let reported = match binary_version(binary, VERSION_DEADLINE) {
        Ok(reported) => reported,
        Err(error) => {
            tracing::warn!(%error, "claude version unknown; starting anyway");

            return Ok(());
        }
    };

    match upgrade_message("Claude Code", &reported, MINIMUM_CLI, "claude update") {
        Some(message) => Err(AdapterError::Spawn(message)),
        None => Ok(()),
    }
}

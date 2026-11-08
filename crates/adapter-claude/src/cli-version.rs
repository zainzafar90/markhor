use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_version::{AgentVersion, binary_version, upgrade_message};

/* assumed oldest line taking our flags */
pub const MINIMUM_CLI: AgentVersion = AgentVersion::new(2, 1, 0);
pub const UPGRADE_HINT: &str = "claude update";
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

    match upgrade_message("Claude Code", &reported, MINIMUM_CLI, UPGRADE_HINT) {
        Some(message) => Err(AdapterError::Unsupported(message)),
        None => Ok(()),
    }
}

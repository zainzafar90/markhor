use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_version::{AgentVersion, binary_version, upgrade_message};

/* prompt `disposition`; older pi hangs on commands */
pub const MIN_PI: AgentVersion = AgentVersion::new(0, 99, 0);

const VERSION_DEADLINE: Duration = Duration::from_secs(5);
pub const UPGRADE: &str = "npm install -g @earendil-works/pi-coding-agent";

/* unknown versions run; a known old one cannot */
pub fn refuse_old_pi(binary: &Path) -> Result<(), AdapterError> {
    let reported = match binary_version(binary, VERSION_DEADLINE) {
        Ok(reported) => reported,
        Err(error) => {
            tracing::warn!(%error, "pi version unknown; starting it anyway");

            return Ok(());
        }
    };

    match upgrade_message("pi", &reported, MIN_PI, UPGRADE) {
        Some(message) => Err(AdapterError::Unsupported(message)),
        None => Ok(()),
    }
}

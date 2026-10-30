use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_version::{AgentVersion, binary_version, upgrade_message};

/* oldest release whose --help lists print, resume and stream-json */
pub const MIN_CURSOR: AgentVersion = AgentVersion::new(2025, 9, 12);

const VERSION_DEADLINE: Duration = Duration::from_secs(5);
pub const UPGRADE: &str = "cursor-agent update";

/* unknown versions run; a known old one cannot */
pub fn refuse_old_cursor(binary: &Path) -> Result<(), AdapterError> {
    let reported = match binary_version(binary, VERSION_DEADLINE) {
        Ok(reported) => reported,
        Err(error) => {
            tracing::warn!(%error, "cursor-agent version unknown; starting it anyway");

            return Ok(());
        }
    };

    match upgrade_message("Cursor", &reported, MIN_CURSOR, UPGRADE) {
        Some(message) => Err(AdapterError::Spawn(message)),
        None => Ok(()),
    }
}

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

/* oldest cli seen to accept --thinking-display */
pub const THINKING_DISPLAY_CLI: AgentVersion = AgentVersion::new(2, 1, 319);

/* older clis refuse the flag outright */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThinkingDisplay {
    Supported,
    Unsupported,
}

impl ThinkingDisplay {
    pub fn of(binary: &Path) -> Self {
        if takes_thinking_display(binary) {
            Self::Supported
        } else {
            Self::Unsupported
        }
    }
}

/* unknown or older versions never get the flag */
fn takes_thinking_display(binary: &Path) -> bool {
    binary_version(binary, VERSION_DEADLINE)
        .ok()
        .and_then(|reported| AgentVersion::find(&reported))
        .is_some_and(|version| version >= THINKING_DISPLAY_CLI)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn cli_reporting(version: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("claude");

        std::fs::write(
            &path,
            format!("#!/bin/sh\necho '{version} (Claude Code)'\n"),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

        (dir, path)
    }

    #[test]
    fn only_a_cli_new_enough_gets_the_thinking_flag() {
        let (_old_dir, old) = cli_reporting("2.1.300");
        let (_new_dir, new) = cli_reporting("2.1.319");

        assert_eq!(ThinkingDisplay::of(&old), ThinkingDisplay::Unsupported);
        assert_eq!(ThinkingDisplay::of(&new), ThinkingDisplay::Supported);
        assert_eq!(
            ThinkingDisplay::of(Path::new("/no/such/claude")),
            ThinkingDisplay::Unsupported
        );
    }
}

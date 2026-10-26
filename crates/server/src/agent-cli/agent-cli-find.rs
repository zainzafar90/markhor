use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::spec::{CliSpec, spec_of};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Located {
    OnPath(PathBuf),
    /* reported only; never run */
    OffPath(PathBuf),
    Missing,
}

pub fn locate(spec: &CliSpec, config: &AgentCliConfig) -> Located {
    let wanted = config
        .overrides
        .get(&spec.harness)
        .cloned()
        .unwrap_or_else(|| PathBuf::from(spec.binary));

    if let Some(found) = on_path(&wanted, config) {
        return Located::OnPath(found);
    }

    if config.overrides.contains_key(&spec.harness) {
        return Located::Missing;
    }

    config
        .usual_dirs
        .iter()
        .map(|dir| dir.join(spec.binary))
        .find(|candidate| is_executable(candidate))
        .map_or(Located::Missing, Located::OffPath)
}

/* the file checks run off the async threads */
pub async fn locate_blocking(spec: &CliSpec, config: &AgentCliConfig) -> Result<Located, String> {
    let harness = spec.harness;
    let config = config.clone();

    tokio::task::spawn_blocking(move || {
        let spec = spec_of(harness).ok_or_else(|| "no such managed agent".to_owned())?;

        Ok(locate(spec, &config))
    })
    .await
    .map_err(|error| format!("the agent lookup stopped: {error}"))?
}

fn on_path(wanted: &Path, config: &AgentCliConfig) -> Option<PathBuf> {
    if wanted.components().count() > 1 {
        return is_executable(wanted).then(|| wanted.to_path_buf());
    }

    let dirs = config.path.as_ref()?;

    std::env::split_paths(dirs)
        .map(|dir| dir.join(wanted))
        .find(|candidate| is_executable(candidate))
}

fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
#[path = "agent-cli-find-tests.rs"]
mod tests;

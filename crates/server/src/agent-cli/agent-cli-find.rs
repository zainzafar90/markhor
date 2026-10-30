use std::ffi::OsStr;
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

    let alt = spec
        .alt_binary
        .map(PathBuf::from)
        .filter(|_| !config.overrides.contains_key(&spec.harness));

    for name in std::iter::once(&wanted).chain(alt.as_ref()) {
        if let Some(found) = on_path(name, config.path.as_deref()) {
            return Located::OnPath(found);
        }
    }

    if config.overrides.contains_key(&spec.harness) {
        return Located::Missing;
    }

    let names: Vec<&str> = std::iter::once(spec.binary)
        .chain(spec.alt_binary)
        .collect();

    names
        .iter()
        .flat_map(|name| config.usual_dirs.iter().map(move |dir| dir.join(name)))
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

pub fn on_path(wanted: &Path, path: Option<&OsStr>) -> Option<PathBuf> {
    if wanted.components().count() > 1 {
        return is_executable(wanted).then(|| wanted.to_path_buf());
    }

    std::env::split_paths(path?)
        .map(|dir| dir.join(wanted))
        .find(|candidate| is_executable(candidate))
}

pub fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
#[path = "agent-cli-find-tests.rs"]
mod tests;

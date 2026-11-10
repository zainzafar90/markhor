use std::ffi::OsStr;
use std::path::PathBuf;
use std::time::Duration;

use markhor_contract::project_env::ProjectEnv;

use super::env_parse::parse_env;
use super::read::{READ_TIMEOUT, resolve_env};
use super::reference::is_reference;
use crate::op_error::OpError;
use crate::project::file::{FileRead, read_text};

/* resolved now, for one process; never kept */
pub async fn project_env(root: &str) -> Result<ProjectEnv, OpError> {
    project_env_with(root, OsStr::new("op"), READ_TIMEOUT).await
}

pub async fn project_env_with(
    root: &str,
    program: &OsStr,
    timeout: Duration,
) -> Result<ProjectEnv, OpError> {
    let root = PathBuf::from(root);
    let read = tokio::task::spawn_blocking(move || read_text(&root))
        .await
        .map_err(|error| OpError::Persistence(format!("markhor.json read failed: {error}")))??;
    let FileRead::Text(text) = read else {
        return Ok(ProjectEnv::default());
    };
    let entries = parse_env(&text).map_err(OpError::invalid)?;
    let references: Vec<bool> = entries.iter().map(|(_, v)| is_reference(v)).collect();
    let resolved = resolve_env(program, entries, timeout)
        .await
        .map_err(|error| OpError::invalid(error.to_string()))?;
    let hidden = resolved
        .iter()
        .zip(references)
        .filter(|(_, secret)| *secret)
        .map(|((_, value), _)| value.clone())
        .collect();

    Ok(ProjectEnv::new(resolved, hidden))
}

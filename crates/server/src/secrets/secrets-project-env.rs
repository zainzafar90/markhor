use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_contract::project_env::ProjectEnv;

use super::approvals::{data_dir, is_approved};
use super::env_parse::parse_env;
use super::read::{READ_TIMEOUT, resolve_env};
use super::reference::is_reference;
use crate::op_error::OpError;
use crate::project::file::{FileRead, read_text};

pub type Entries = Vec<(String, String)>;

/* only an approved map is resolved; never kept */
pub async fn project_env(root: &str) -> Result<ProjectEnv, OpError> {
    project_env_with(root, data_dir().ok(), OsStr::new("op"), READ_TIMEOUT).await
}

/* absent file or key: empty */
pub async fn declared_env(root: &str) -> Result<Entries, OpError> {
    let root = PathBuf::from(root);
    let read = tokio::task::spawn_blocking(move || read_text(&root))
        .await
        .map_err(|error| OpError::Persistence(format!("markhor.json read failed: {error}")))??;

    match read {
        FileRead::Text(text) => parse_env(&text).map_err(OpError::invalid),
        _ => Ok(Vec::new()),
    }
}

pub async fn project_env_with(
    root: &str,
    dir: Option<&Path>,
    program: &OsStr,
    timeout: Duration,
) -> Result<ProjectEnv, OpError> {
    let entries = declared_env(root).await?;

    if entries.is_empty() {
        return Ok(ProjectEnv::default());
    }

    let dir = dir.ok_or_else(|| OpError::invalid("the data folder is not known"))?;

    if !approved(root, dir, &entries).await? {
        return Err(OpError::invalid(super::env_gate::refusal(root, &entries)));
    }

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

/* count of approved entries, without reading any secret */
pub async fn approved_count(root: &str) -> Result<usize, OpError> {
    let entries = declared_env(root).await?;
    let dir = data_dir().map_err(OpError::invalid)?;

    match approved(root, dir, &entries).await? {
        true => Ok(entries.len()),
        false => Ok(0),
    }
}

async fn approved(root: &str, dir: &Path, entries: &Entries) -> Result<bool, OpError> {
    let (root, dir, entries) = (root.to_owned(), dir.to_path_buf(), entries.clone());

    tokio::task::spawn_blocking(move || is_approved(&dir, &root, &entries))
        .await
        .map_err(|error| OpError::Persistence(format!("approval check failed: {error}")))?
        .map_err(|error| OpError::invalid(format!("project env approvals unavailable: {error}")))
}

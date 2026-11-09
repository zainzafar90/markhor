use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncReadExt;

use crate::git::command::{Tool, ToolError, kill_group, spawn};
use crate::git::ls_files::LS_FILES;
use crate::git::repo::is_not_a_repo;
use crate::project::paths::WORKTREES_DIR;
use crate::project_search::index_attrs::without_binary_attributes;
use crate::project_search::index_scan::in_scope;

pub const MAX_PATHS: usize = 300_000;
const MAX_LIST_BYTES: usize = 48 * 1024 * 1024;
const LIST_LIMIT: Duration = Duration::from_secs(30);

/* empty pattern lists every non-binary file */
const NO_REPO: &[&str] = &[
    "grep",
    "--no-index",
    "--exclude-standard",
    "-I",
    "-l",
    "-z",
    "-e",
    "",
];

#[derive(Debug, thiserror::Error)]
pub enum ListFailed {
    #[error("the folder has too many files to index")]
    TooLarge,
    #[error("listing the folder timed out")]
    TimedOut,
    #[error("{0}")]
    Tool(String),
}

impl From<ToolError> for ListFailed {
    fn from(error: ToolError) -> Self {
        Self::Tool(error.to_string())
    }
}

struct Listed {
    success: bool,
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
}

/* none: not a repo; names are raw bytes */
pub async fn list_repo_bytes(
    root: &Path,
    scope: Option<&str>,
) -> Result<Option<Vec<Vec<u8>>>, ListFailed> {
    let listed = run(root, LS_FILES).await?;

    if listed.success {
        let names = raw_paths(&listed.stdout, scope)?;

        return without_binary_attributes(root, names).await.map(Some);
    }

    if !is_not_a_repo(&listed.stderr) {
        return Err(ListFailed::Tool(format!("git failed: {}", listed.stderr)));
    }

    Ok(None)
}

pub async fn list_paths(root: &Path) -> Result<Vec<String>, ListFailed> {
    list_scoped(root, None).await
}

/* scope applies before the path cap */
pub async fn list_scoped(root: &Path, scope: Option<&str>) -> Result<Vec<String>, ListFailed> {
    if let Some(listed) = list_repo_bytes(root, scope).await? {
        return Ok(utf8_sorted(listed));
    }

    let listed = run(root, NO_REPO).await?;

    grep_exit_ok(&listed)?;

    raw_paths(&listed.stdout, scope).map(utf8_sorted)
}

/* grep exits 1 when nothing matched */
fn grep_exit_ok(listed: &Listed) -> Result<(), ListFailed> {
    if matches!(listed.code, Some(0 | 1)) {
        return Ok(());
    }

    Err(ListFailed::Tool(format!("git failed: {}", listed.stderr)))
}

async fn run(root: &Path, args: &[&str]) -> Result<Listed, ListFailed> {
    let mut child = spawn(Tool::Git, root, args)?;
    let group = child.id();
    let work = async {
        let mut stdout = Vec::new();
        let pipe = child
            .stdout
            .take()
            .ok_or_else(|| ListFailed::Tool("git output pipe missing".to_owned()))?;

        pipe.take(MAX_LIST_BYTES as u64 + 1)
            .read_to_end(&mut stdout)
            .await
            .map_err(|error| ListFailed::Tool(format!("cannot read the listing: {error}")))?;

        if stdout.len() > MAX_LIST_BYTES {
            kill_group(group);

            return Err(ListFailed::TooLarge);
        }

        let output = child
            .wait_with_output()
            .await
            .map_err(|error| ListFailed::Tool(format!("git did not finish: {error}")))?;

        Ok(Listed {
            success: output.status.success(),
            code: output.status.code(),
            stdout,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    };

    match tokio::time::timeout(LIST_LIMIT, work).await {
        Ok(listed) => listed,
        Err(_) => {
            kill_group(group);

            Err(ListFailed::TimedOut)
        }
    }
}

fn utf8_sorted(raw: Vec<Vec<u8>>) -> Vec<String> {
    let mut kept: Vec<String> = raw
        .into_iter()
        .filter_map(|name| String::from_utf8(name).ok())
        .collect();

    kept.sort_unstable();

    kept
}

/* only in-scope paths count toward the limit */
fn raw_paths(stdout: &[u8], scope: Option<&str>) -> Result<Vec<Vec<u8>>, ListFailed> {
    let mut kept = Vec::new();

    for raw in stdout.split(|byte| *byte == 0) {
        let name = String::from_utf8_lossy(raw);

        if !keep(&name) || !in_scope(&name, scope) {
            continue;
        }

        if kept.len() == MAX_PATHS {
            return Err(ListFailed::TooLarge);
        }

        kept.push(raw.to_vec());
    }

    Ok(kept)
}

/* never .git, worktrees, or paths climbing out */
pub fn keep(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') {
        return false;
    }

    if path.split('/').next() == Some(WORKTREES_DIR) {
        return false;
    }

    path.split('/')
        .all(|part| !matches!(part, ".git" | ".." | "" | "."))
}

#[cfg(test)]
#[path = "project-search-index-list-tests.rs"]
mod tests;

use std::path::{Path, PathBuf};
use std::time::Duration;

use zenro_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::project_search::args::Mode;
use crate::project_search::index_list::{ListFailed, MAX_PATHS, list_repo_paths};

/* an argument list this long still starts git */
const MAX_SKIPPED: usize = 1000;

pub enum Bounded {
    /* files git must not load: past the size cap */
    Skip(Vec<String>),
    NotARepo,
    TimedOut,
}

/* git grep loads a whole file before it can tell it is binary */
pub async fn oversized(
    root: &Path,
    mode: Mode,
    cap: u64,
    limit: Duration,
) -> Result<Bounded, OpError> {
    let work = async {
        let paths = match mode {
            Mode::Repo => match list_repo_paths(root).await {
                Ok(Some(paths)) => paths,
                Ok(None) => return Ok(Bounded::NotARepo),
                Err(ListFailed::TimedOut) => return Ok(Bounded::TimedOut),
                Err(error) => return Err(list_error(error)),
            },
            Mode::NoIndex => walk(root).await?,
        };

        sized(root, paths, cap).await.map(Bounded::Skip)
    };

    match tokio::time::timeout(limit, work).await {
        Ok(bounded) => bounded,
        Err(_) => Ok(Bounded::TimedOut),
    }
}

async fn sized(root: &Path, paths: Vec<String>, cap: u64) -> Result<Vec<String>, OpError> {
    let root = root.to_path_buf();
    let found = tokio::task::spawn_blocking(move || {
        paths
            .into_iter()
            .filter(|path| {
                std::fs::symlink_metadata(root.join(path))
                    .is_ok_and(|meta| meta.is_file() && meta.len() > cap)
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|error| OpError::Persistence(format!("size check failed: {error}")))?;

    if found.len() > MAX_SKIPPED {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "too many large files to search safely",
        ));
    }

    Ok(found)
}

/* no listing command works outside a repo; links are never followed */
async fn walk(root: &Path) -> Result<Vec<String>, OpError> {
    let root = root.to_path_buf();

    tokio::task::spawn_blocking(move || walk_files(&root))
        .await
        .map_err(|error| OpError::Persistence(format!("folder walk failed: {error}")))?
}

fn walk_files(root: &Path) -> Result<Vec<String>, OpError> {
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut files = Vec::new();

    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();

            if kind.is_dir() && entry.file_name() != ".git" {
                pending.push(path);
            } else if kind.is_file()
                && let Some(relative) = path.strip_prefix(root).ok().and_then(Path::to_str)
            {
                files.push(relative.to_owned());
            }

            if files.len() > MAX_PATHS {
                return Err(list_error(ListFailed::TooLarge));
            }
        }
    }

    Ok(files)
}

fn list_error(error: ListFailed) -> OpError {
    match error {
        ListFailed::TooLarge => OpError::rejected(
            ErrorCode::Unsupported,
            "the folder has too many files to search safely",
        ),
        other => OpError::rejected(ErrorCode::GitFailed, format!("cannot list files: {other}")),
    }
}

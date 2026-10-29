use std::fs::FileType;
use std::io;
use std::path::{Path, PathBuf};

use zenro_contract::session_lines::modified_ms;
use zenro_contract::session_store::{SOURCE_FILE_CAP, is_uuid};

#[derive(Debug, Clone)]
pub struct Rollout {
    pub path: PathBuf,
    /* the UUID that ends the file name */
    pub id: String,
    pub modified_ms: u64,
    pub size_bytes: u64,
}

const ENTRY_BUDGET: usize = 16_384;

struct Budget {
    remaining: usize,
    truncated: bool,
}

fn sorted_dir(
    dir: &Path,
    keep: fn(&FileType) -> bool,
    budget: &mut Budget,
) -> io::Result<Vec<PathBuf>> {
    if budget.truncated {
        return Ok(Vec::new());
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();

    for entry in entries {
        if budget.remaining == 0 {
            budget.truncated = true;

            break;
        }

        budget.remaining -= 1;

        let path = entry?.path();
        let kind = match path.metadata() {
            Ok(metadata) => metadata.file_type(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };

        if keep(&kind) {
            paths.push(path);
        }
    }

    paths.sort_by(|a, b| b.cmp(a));

    Ok(paths)
}

fn is_rollout(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(".jsonl"))
}

/* sessions/YYYY/MM/DD, newest created first, capped */
pub fn rollouts(root: &Path) -> io::Result<(Vec<PathBuf>, bool)> {
    let mut found = Vec::new();
    let mut budget = Budget {
        remaining: ENTRY_BUDGET,
        truncated: false,
    };

    for year in sorted_dir(&root.join("sessions"), FileType::is_dir, &mut budget)? {
        for month in sorted_dir(&year, FileType::is_dir, &mut budget)? {
            for day in sorted_dir(&month, FileType::is_dir, &mut budget)? {
                found.extend(
                    sorted_dir(&day, FileType::is_file, &mut budget)?
                        .into_iter()
                        .filter(|path| is_rollout(path)),
                );

                if found.len() > SOURCE_FILE_CAP {
                    found.truncate(SOURCE_FILE_CAP);
                    return Ok((found, true));
                }
            }
        }
    }

    Ok((found, budget.truncated))
}

pub fn stat_all(paths: Vec<PathBuf>) -> Vec<Rollout> {
    let mut stated: Vec<Rollout> = paths
        .into_iter()
        .filter_map(|path| {
            let metadata = std::fs::metadata(&path).ok()?;

            Some(Rollout {
                id: file_id(&path)?,
                modified_ms: modified_ms(&metadata),
                size_bytes: metadata.len(),
                path,
            })
        })
        .collect();

    stated.sort_by(|a, b| (b.modified_ms, &b.id).cmp(&(a.modified_ms, &a.id)));
    stated
}

pub fn file_id(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;

    is_uuid(id).then(|| id.to_owned())
}

#[cfg(test)]
#[path = "session-walk-budget-tests.rs"]
mod budget_tests;

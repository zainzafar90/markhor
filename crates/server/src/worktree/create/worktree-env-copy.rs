use std::path::{Component, Path, PathBuf};

use crate::op_error::OpError;
use crate::worktree::env_write::{MAX_TOTAL_BYTES, copy_one, pin_folder};

const MAX_ENTRIES: usize = 50;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CopyReport {
    pub copied: Vec<String>,
    pub skipped: Vec<String>,
}

impl CopyReport {
    pub fn detail(&self) -> Option<String> {
        if self.copied.is_empty() && self.skipped.is_empty() {
            return None;
        }

        Some(format!(
            "copied {}; skipped {}",
            self.copied.len(),
            self.skipped.join(", ")
        ))
    }
}

/* relative; no traversal; only one trailing wildcard */
pub fn require_copy_paths(paths: &[String]) -> Result<(), OpError> {
    if paths.len() > MAX_ENTRIES {
        return Err(OpError::invalid("too many files in the copy list"));
    }

    for text in paths {
        let path = Path::new(text);
        let plain = path
            .components()
            .all(|part| matches!(part, Component::Normal(_)));

        if text.is_empty() || !plain || text.matches('*').count() > 1 {
            return Err(OpError::invalid(format!("bad copy path {text:.60}")));
        }
    }

    Ok(())
}

/* trailing wildcards match the final component's prefix */
fn expand(project: &Path, text: &str) -> Vec<PathBuf> {
    let Some((head, _)) = text.split_once('*') else {
        return vec![PathBuf::from(text)];
    };
    let (parent, prefix) = match head.rsplit_once('/') {
        Some((parent, prefix)) => (PathBuf::from(parent), prefix),
        None => (PathBuf::new(), head),
    };
    let Ok(entries) = std::fs::read_dir(project.join(&parent)) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
        .map(|entry| parent.join(entry.file_name()))
        .take(MAX_ENTRIES + 1)
        .collect();

    found.sort();

    found
}

pub fn copy_env_files(project: &Path, folder: &Path, paths: &[String]) -> CopyReport {
    let mut report = CopyReport::default();

    if paths.is_empty() {
        return report;
    }

    let roots =
        pin_folder(project).and_then(|project| pin_folder(folder).map(|folder| (project, folder)));
    let (source, target) = match roots {
        Ok(roots) => roots,
        Err(error) => {
            report.skipped.push(format!("copy refused ({error})"));

            return report;
        }
    };
    copy_pinned(&source, &target, paths)
}

pub fn copy_env_to_pinned(
    project: &Path,
    target: &crate::files::write_fd::Dir,
    paths: &[String],
) -> CopyReport {
    match pin_folder(project) {
        Ok(source) => copy_pinned(&source, target, paths),
        Err(error) => CopyReport {
            copied: Vec::new(),
            skipped: vec![format!("copy refused ({error})")],
        },
    }
}

fn copy_pinned(
    source: &crate::files::write_fd::Dir,
    target: &crate::files::write_fd::Dir,
    paths: &[String],
) -> CopyReport {
    let mut report = CopyReport::default();
    let mut candidates = std::collections::BTreeSet::new();

    for text in paths {
        for relative in expand(source.path(), text) {
            candidates.insert(relative);

            if candidates.len() > MAX_ENTRIES {
                report.skipped.push("file count limit reached".to_owned());

                break;
            }
        }

        if candidates.len() > MAX_ENTRIES {
            break;
        }
    }

    let mut remaining = MAX_TOTAL_BYTES;

    for relative in candidates.into_iter().take(MAX_ENTRIES) {
        let label = relative.to_string_lossy().into_owned();

        match copy_one(source, target, &relative, &mut remaining) {
            Ok(()) => report.copied.push(label),
            Err(reason) => report.skipped.push(format!("{label} ({reason})")),
        }
    }

    report
}

#[cfg(test)]
#[path = "worktree-env-copy-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "worktree-filesystem-safety-tests.rs"]
mod filesystem_safety;

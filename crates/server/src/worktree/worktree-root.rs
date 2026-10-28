use std::path::{Component, Path, PathBuf};

use zenro_contract::ids::{ConversationId, ProjectId};

use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_text};
use crate::worktree::config::WorktreeConfig;

/* default: inside the project; custom: <root>/<project>/<chat> */
pub fn folder_for(
    project: &Path,
    project_id: ProjectId,
    chat: ConversationId,
    config: &WorktreeConfig,
) -> PathBuf {
    match &config.root {
        Some(root) => root.join(project_id.to_string()).join(chat.to_string()),
        None => project.join(WORKTREES_DIR).join(chat.to_string()),
    }
}

/* `~/` expands; the result is canonical, never a filesystem root or inside .git */
pub fn validate_root(text: &str, home: &Path) -> Result<PathBuf, OpError> {
    let expanded = match text.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(text),
    };

    if !expanded.is_absolute() {
        return Err(OpError::invalid("the worktrees folder must be absolute"));
    }

    std::fs::create_dir_all(&expanded)
        .map_err(|error| OpError::invalid(format!("cannot use that folder: {error}")))?;

    let canonical = std::fs::canonicalize(&expanded)
        .map_err(|error| OpError::invalid(format!("cannot resolve that folder: {error}")))?;

    if canonical.parent().is_none() {
        return Err(OpError::invalid("the worktrees folder cannot be a root"));
    }

    if inside_git_dir(&canonical) {
        return Err(OpError::invalid(
            "the worktrees folder cannot be inside a .git folder",
        ));
    }

    path_text(&canonical)?;

    Ok(canonical)
}

fn inside_git_dir(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::Normal(name) if name == ".git"))
}

/* every folder Zenro may create or delete worktrees in */
pub fn managed_roots(project: &Path, config: &WorktreeConfig) -> Vec<PathBuf> {
    let mut roots = vec![project.join(WORKTREES_DIR)];

    roots.extend(config.root.iter().cloned());
    roots.extend(config.previous_roots.iter().cloned());

    roots
        .into_iter()
        .filter_map(|root| std::fs::canonicalize(root).ok())
        .collect()
}

/* resolves symlinks first; the root itself is not a worktree */
pub fn is_managed(path: &Path, roots: &[PathBuf]) -> bool {
    let Ok(canonical) = std::fs::canonicalize(path) else {
        return false;
    };

    roots
        .iter()
        .any(|root| canonical.starts_with(root) && canonical != *root)
}

pub fn require_managed(path: &Path, roots: &[PathBuf]) -> Result<(), OpError> {
    match is_managed(path, roots) {
        true => Ok(()),
        false => Err(OpError::invalid(
            "that folder is not inside a managed worktrees folder",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_must_be_absolute_and_outside_dot_git() {
        let dir = tempfile::tempdir().unwrap();

        assert!(validate_root("relative/x", dir.path()).is_err());
        assert!(validate_root("/", dir.path()).is_err());

        let bad = dir.path().join("repo/.git/wt");

        assert!(validate_root(bad.to_str().unwrap(), dir.path()).is_err());
        assert!(validate_root("~/wts", dir.path()).is_ok());
    }

    #[test]
    fn a_symlink_out_of_the_root_is_not_managed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        let outside = dir.path().join("outside");

        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
        std::fs::create_dir_all(root.join("real")).unwrap();

        let roots = vec![std::fs::canonicalize(&root).unwrap()];

        assert!(is_managed(&root.join("real"), &roots));
        assert!(!is_managed(&root.join("link"), &roots));
        assert!(!is_managed(&root, &roots));
    }
}

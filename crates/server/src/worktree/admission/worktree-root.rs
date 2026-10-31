use std::path::{Component, Path, PathBuf};

use markhor_contract::ids::{ConversationId, ProjectId};

use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_text};
use crate::worktree::config::WorktreeConfig;

/* default: inside the project; custom: <root>/<project>/<chat> */
pub fn folder_for(
    project: &Path,
    project_id: ProjectId,
    chat: ConversationId,
    config: &WorktreeConfig,
) -> Result<crate::worktree::root_pin::PinnedWorktree, OpError> {
    let configured = config
        .root
        .clone()
        .unwrap_or_else(|| project.join(WORKTREES_DIR));
    let root = validate_root(&path_text(&configured)?, project)?;
    let pinned = crate::files::write_fd::Dir::open_pinned(&root)
        .map_err(|error| OpError::invalid(format!("cannot pin worktrees root: {error}")))?;
    let parent = match config.root {
        Some(_) => pinned
            .descend(std::ffi::OsStr::new(&project_id.to_string()), true)
            .map_err(|error| {
                OpError::invalid(format!("cannot use project worktrees folder: {error}"))
            })?,
        None => pinned,
    };
    let folder = parent.path().join(chat.to_string());

    if std::fs::symlink_metadata(&folder).is_ok() {
        crate::worktree::env_write::pin_folder(&folder)
            .map_err(|error| OpError::invalid(format!("cannot pin worktree folder: {error}")))?;
        require_managed(&folder, &[root])?;
    }

    Ok(crate::worktree::root_pin::PinnedWorktree {
        parent,
        name: chat.to_string(),
    })
}

/* expand home; canonicalize; forbid roots and .git */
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

    require_safe_root(&canonical)?;

    Ok(canonical)
}

fn require_safe_root(root: &Path) -> Result<(), OpError> {
    if root.parent().is_none() {
        return Err(OpError::invalid("the worktrees folder cannot be a root"));
    }

    if inside_git_dir(root) {
        return Err(OpError::invalid(
            "the worktrees folder cannot be inside a .git folder",
        ));
    }

    path_text(root)?;

    Ok(())
}

fn resolved_root(root: &Path) -> Option<PathBuf> {
    let canonical = std::fs::canonicalize(root).ok()?;

    require_safe_root(&canonical).ok()?;

    Some(canonical)
}

fn inside_git_dir(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::Normal(name) if name == ".git"))
}

/* all folders permitting worktree creation and deletion */
pub fn managed_roots(project: &Path, config: &WorktreeConfig) -> Vec<PathBuf> {
    let mut roots = vec![project.join(WORKTREES_DIR)];

    roots.extend(config.root.iter().cloned());
    roots.extend(config.previous_roots.iter().cloned());

    roots
        .into_iter()
        .filter_map(|root| resolved_root(&root))
        .collect()
}

/* resolve symlinks; exclude the managed root itself */
pub fn is_managed(path: &Path, roots: &[PathBuf]) -> bool {
    let Ok(canonical) = std::fs::canonicalize(path) else {
        return false;
    };

    roots
        .iter()
        .filter_map(|root| resolved_root(root))
        .any(|root| canonical.starts_with(&root) && canonical != root)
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

    #[test]
    fn roots_resolve_system_parent_aliases_before_pinning() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let alias = base.join("var");

        std::os::unix::fs::symlink(&base, &alias).unwrap();

        let root = alias.join("managed");
        let resolved = validate_root(root.to_str().unwrap(), &base).unwrap();

        assert_eq!(resolved, base.join("managed"));
        assert!(crate::files::write_fd::Dir::open_pinned(&resolved).is_ok());
    }
}

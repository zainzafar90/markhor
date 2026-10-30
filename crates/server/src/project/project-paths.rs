use std::path::{Component, Path, PathBuf};

use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;

pub const WORKTREES_DIR: &str = ".markhor-worktrees";

/* home is canonical; folder paths never leave it */
#[derive(Debug, Clone)]
pub struct WorkspaceRoots {
    pub home: PathBuf,
    pub projects_root: PathBuf,
}

impl WorkspaceRoots {
    pub fn resolve(home: &Path, projects_root: Option<&Path>) -> Result<Self, String> {
        let home = std::fs::canonicalize(home)
            .map_err(|error| format!("home {}: {error}", home.display()))?;
        let projects_root = match projects_root {
            Some(root) if root.is_absolute() => root.to_path_buf(),
            Some(root) => {
                return Err(format!(
                    "--projects-root {} must be absolute",
                    root.display()
                ));
            }
            None => home.join("projects"),
        };

        Ok(Self {
            home,
            projects_root,
        })
    }

    /* created on first use, then canonical */
    pub fn ensure_projects_root(&self) -> Result<PathBuf, OpError> {
        std::fs::create_dir_all(&self.projects_root)
            .and_then(|()| std::fs::canonicalize(&self.projects_root))
            .map_err(|error| OpError::Persistence(format!("projects root: {error}")))
    }

    /* an absolute folder path a body named */
    pub fn folder(&self, text: &str) -> Result<PathBuf, OpError> {
        let path = Path::new(text);

        if !path.is_absolute() {
            return Err(OpError::invalid("path must be absolute"));
        }

        let canonical = existing_folder(path)?;

        self.inside_home(&canonical)?;

        Ok(canonical)
    }

    pub fn inside_home(&self, canonical: &Path) -> Result<(), OpError> {
        if !canonical.starts_with(&self.home) {
            return Err(OpError::rejected(
                ErrorCode::PathOutsideHome,
                "path resolves outside the home folder",
            ));
        }

        Ok(())
    }
}

pub fn existing_folder(path: &Path) -> Result<PathBuf, OpError> {
    let canonical = std::fs::canonicalize(path).map_err(|_| path_not_found())?;

    if !canonical.is_dir() {
        return Err(path_not_found());
    }

    Ok(canonical)
}

pub fn path_not_found() -> OpError {
    OpError::rejected(ErrorCode::PathNotFound, "no folder at that path")
}

pub fn path_text(path: &Path) -> Result<String, OpError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| OpError::invalid("path must be valid UTF-8"))
}

/* browse paths: relative, no .., no hidden parts */
pub fn relative_parts(text: &str) -> Result<PathBuf, OpError> {
    let trimmed = text.trim_matches('/');

    if text.starts_with('/') {
        return Err(OpError::invalid("path must be relative to home"));
    }

    let mut relative = PathBuf::new();

    for component in Path::new(trimmed).components() {
        match component {
            Component::Normal(part) if !part.to_string_lossy().starts_with('.') => {
                relative.push(part);
            }
            Component::CurDir => {}
            _ => return Err(OpError::invalid("path must not hold .. or hidden folders")),
        }
    }

    Ok(relative)
}

#[cfg(test)]
mod tests {
    use super::relative_parts;

    #[test]
    fn relative_parts_refuses_escapes_and_hidden_parts() {
        assert!(relative_parts("projects/site").is_ok());
        assert!(relative_parts("").is_ok());
        assert!(relative_parts("/etc").is_err());
        assert!(relative_parts("a/../../etc").is_err());
        assert!(relative_parts(".ssh").is_err());
    }
}

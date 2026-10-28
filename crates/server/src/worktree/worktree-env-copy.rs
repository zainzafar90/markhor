use std::path::{Component, Path, PathBuf};

use crate::op_error::OpError;

const MAX_ENTRIES: usize = 50;
const MAX_FILE_BYTES: u64 = 1024 * 1024;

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

/* relative, no .., at most one trailing * in the last part */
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

/* a trailing * in the last part matches by prefix */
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
        .collect();

    found.sort();

    found
}

/* never follows a symlink: not the file, not a parent */
fn copy_one(project: &Path, folder: &Path, relative: &Path) -> Result<(), String> {
    let source = project.join(relative);
    let meta = std::fs::symlink_metadata(&source).map_err(|_| "missing".to_owned())?;

    if !meta.is_file() {
        return Err("not a plain file".to_owned());
    }

    if meta.len() > MAX_FILE_BYTES {
        return Err("too large".to_owned());
    }

    let real = std::fs::canonicalize(&source).map_err(|_| "unreadable".to_owned())?;
    let root = std::fs::canonicalize(project).map_err(|_| "unreadable".to_owned())?;

    if !real.starts_with(&root) {
        return Err("outside the project".to_owned());
    }

    let target = folder.join(relative);

    if target.exists() {
        return Err("already there".to_owned());
    }

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    std::fs::copy(&real, &target)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub fn copy_env_files(project: &Path, folder: &Path, paths: &[String]) -> CopyReport {
    let mut report = CopyReport::default();

    for text in paths {
        for relative in expand(project, text) {
            let label = relative.to_string_lossy().into_owned();

            match copy_one(project, folder, &relative) {
                Ok(()) => report.copied.push(label),
                Err(reason) => report.skipped.push(format!("{label} ({reason})")),
            }
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_plain_files_and_skips_symlinks_and_big_ones() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("p");
        let folder = dir.path().join("f");

        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(project.join(".env"), "A=1\n").unwrap();
        std::fs::write(project.join(".env.local"), "B=2\n").unwrap();
        std::fs::write(project.join("big.env"), vec![0u8; 2 * 1024 * 1024]).unwrap();
        std::fs::write(dir.path().join("secret"), "x").unwrap();
        std::os::unix::fs::symlink(dir.path().join("secret"), project.join(".env.link")).unwrap();

        let paths = vec![".env*".to_owned(), "big.env".to_owned()];
        let report = copy_env_files(&project, &folder, &paths);

        assert_eq!(report.copied, vec![".env", ".env.local"]);
        assert_eq!(report.skipped.len(), 2);
        assert!(!folder.join(".env.link").exists());
        assert!(!folder.join("big.env").exists());
    }

    #[test]
    fn copy_paths_must_stay_relative() {
        assert!(require_copy_paths(&[".env".to_owned()]).is_ok());
        assert!(require_copy_paths(&["../x".to_owned()]).is_err());
        assert!(require_copy_paths(&["/etc/passwd".to_owned()]).is_err());
    }
}

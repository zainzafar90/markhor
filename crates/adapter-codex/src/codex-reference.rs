use std::path::{Component, Path, PathBuf};

use markhor_contract::adapter::AdapterError;
use markhor_contract::project::ReferenceDir;

/* roots are canonical; compare canonical targets only */
#[derive(Debug, Default, Clone)]
pub struct ReferenceGuard {
    cwd: PathBuf,
    roots: Vec<PathBuf>,
}

impl ReferenceGuard {
    pub fn new(cwd: &str, references: &[ReferenceDir]) -> Result<Self, AdapterError> {
        let roots = references
            .iter()
            .map(|reference| canonical_root(&reference.path))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            cwd: PathBuf::from(cwd),
            roots,
        })
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /* a write root above a reference covers it */
    pub fn touched_root(&self, raw: &str) -> Option<&Path> {
        if self.roots.is_empty() || raw.is_empty() {
            return None;
        }

        let target = resolved(&self.cwd.join(raw));

        self.roots
            .iter()
            .find(|root| target.starts_with(root) || root.starts_with(&target))
            .map(PathBuf::as_path)
    }
}

pub fn denial(path: &str, root: &Path) -> String {
    format!(
        "Denied in Markhor: {path} is inside the read-only reference folder {}",
        root.display()
    )
}

fn canonical_root(path: &str) -> Result<PathBuf, AdapterError> {
    let invalid = || {
        AdapterError::InvalidRequest(format!(
            "reference folder is not an existing absolute directory: {path}"
        ))
    };

    if !Path::new(path).is_absolute() {
        return Err(invalid());
    }

    let root = Path::new(path).canonicalize().map_err(|_| invalid())?;

    if !root.is_dir() {
        return Err(invalid());
    }

    Ok(root)
}

/* longest existing prefix via realpath, rest lexically */
fn resolved(path: &Path) -> PathBuf {
    for existing in path.ancestors() {
        let Ok(real) = existing.canonicalize() else {
            continue;
        };

        let Ok(rest) = path.strip_prefix(existing) else {
            continue;
        };

        return rest.components().fold(real, |mut out, component| {
            match component {
                Component::ParentDir => {
                    out.pop();
                }
                Component::Normal(part) => out.push(part),
                _ => {}
            }

            out
        });
    }

    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(path: &Path) -> ReferenceDir {
        ReferenceDir {
            path: path.display().to_string(),
            hint: None,
        }
    }

    struct Layout {
        root: tempfile::TempDir,
        work: PathBuf,
        guard: ReferenceGuard,
    }

    fn layout() -> Layout {
        let root = tempfile::TempDir::new().unwrap();
        let work = root.path().join("work");
        let refs = root.path().join("refs");

        std::fs::create_dir_all(work.join("sub")).unwrap();
        std::fs::create_dir_all(refs.join("cards")).unwrap();
        std::os::unix::fs::symlink(&refs, work.join("link")).unwrap();

        let guard = ReferenceGuard::new(&work.display().to_string(), &[reference(&refs)]).unwrap();

        Layout { root, work, guard }
    }

    #[test]
    fn tricks_resolve_back_into_the_reference() {
        let layout = layout();

        let tricks = [
            format!("{}/../refs/cards/a.ts", layout.work.display()),
            format!("{}/refs/", layout.root.path().display()),
            "sub/../../refs/new/b.ts".to_owned(),
            "link/cards/a.ts".to_owned(),
            "link/missing/../x.ts".to_owned(),
        ];

        for trick in tricks {
            assert!(layout.guard.touched_root(&trick).is_some(), "{trick}");
        }
    }

    #[test]
    fn roots_above_a_reference_touch_it_but_project_files_do_not() {
        let layout = layout();
        let sibling = layout.root.path().join("refs-other/x.ts");

        assert!(layout.guard.touched_root("/").is_some());
        assert!(layout.guard.touched_root("..").is_some());
        assert!(layout.guard.touched_root("sub/x.ts").is_none());
        assert!(layout.guard.touched_root(".").is_none());
        assert!(
            layout
                .guard
                .touched_root(&sibling.display().to_string())
                .is_none()
        );
    }

    #[test]
    fn bad_reference_folders_are_rejected() {
        let layout = layout();
        let cwd = layout.work.display().to_string();

        for bad in [layout.work.join("nope"), PathBuf::from("relative/dir")] {
            let result = ReferenceGuard::new(&cwd, &[reference(&bad)]);

            assert!(matches!(result, Err(AdapterError::InvalidRequest(_))));
        }
    }
}

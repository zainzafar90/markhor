use std::path::{Component, Path, PathBuf};

use zenro_contract::adapter::AdapterError;
use zenro_contract::project::ReferenceDir;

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

    pub fn guarded_root(&self, raw: &str) -> Option<&Path> {
        if self.roots.is_empty() || raw.is_empty() {
            return None;
        }

        let target = resolved(&self.cwd.join(raw));

        self.roots
            .iter()
            .find(|root| target.starts_with(root))
            .map(PathBuf::as_path)
    }
}

pub fn denial(path: &str, root: &Path) -> String {
    format!(
        "Denied in Zenro: {path} is inside the read-only reference folder {}",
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

    if root.to_str().is_none() {
        return Err(AdapterError::InvalidRequest(format!(
            "reference folder path is not UTF-8: {path}"
        )));
    }

    Ok(root)
}

/* lexical first, like pi's path.resolve */
fn resolved(path: &Path) -> PathBuf {
    let lexical = lexical(path);

    for existing in lexical.ancestors() {
        let Ok(real) = existing.canonicalize() else {
            continue;
        };

        let Ok(rest) = lexical.strip_prefix(existing) else {
            continue;
        };

        return real.join(rest);
    }

    lexical
}

fn lexical(path: &Path) -> PathBuf {
    path.components()
        .fold(PathBuf::new(), |mut out, component| {
            match component {
                Component::ParentDir => {
                    out.pop();
                }
                Component::CurDir => {}
                other => out.push(other),
            }

            out
        })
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
        _root: tempfile::TempDir,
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
        std::fs::write(refs.join("cards/a.tsx"), "x").unwrap();
        std::os::unix::fs::symlink(refs.join("cards/a.tsx"), work.join("alias.tsx")).unwrap();

        let guard = ReferenceGuard::new(&work.display().to_string(), &[reference(&refs)]).unwrap();

        Layout {
            _root: root,
            work,
            guard,
        }
    }

    #[test]
    fn tricks_resolve_back_into_the_reference() {
        let layout = layout();
        let refs = layout.work.join("../refs");

        let tricks = [
            format!("{}/cards/a.tsx", refs.display()),
            format!("{}/cards/", refs.display()),
            format!("{}/sub/../../refs/new.ts", layout.work.display()),
            "../refs/cards/new-dir/b.ts".to_owned(),
            "link/cards/a.tsx".to_owned(),
            "link/missing/../x.ts".to_owned(),
            "alias.tsx".to_owned(),
            "./sub/../link/".to_owned(),
        ];

        for trick in tricks {
            assert!(layout.guard.guarded_root(&trick).is_some(), "{trick}");
        }
    }

    #[test]
    fn dot_dot_is_lexical_before_symlinks_like_pi() {
        let root = tempfile::TempDir::new().unwrap();
        let work = root.path().join("work");
        let elsewhere = root.path().join("elsewhere/deep");

        std::fs::create_dir_all(work.join("refs")).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, work.join("away")).unwrap();

        let guard = ReferenceGuard::new(
            &work.display().to_string(),
            &[reference(&work.join("refs"))],
        )
        .unwrap();

        assert!(guard.guarded_root("away/../refs/a.ts").is_some());
        assert!(guard.guarded_root("away/../a.ts").is_none());
    }

    #[test]
    fn project_files_and_lookalikes_stay_writable() {
        let layout = layout();
        let lookalike = layout.work.join("../refs-other/x.ts");

        assert!(layout.guard.guarded_root("sub/x.ts").is_none());
        assert!(layout.guard.guarded_root("link/../sub/x.ts").is_none());
        assert!(
            layout
                .guard
                .guarded_root(&lookalike.display().to_string())
                .is_none()
        );
    }

    #[test]
    fn bad_reference_folders_are_rejected() {
        let layout = layout();
        let file = layout.work.join("alias.tsx");
        let missing = layout.work.join("nope");
        let cwd = layout.work.display().to_string();

        for bad in [file, missing, PathBuf::from("relative/dir")] {
            let result = ReferenceGuard::new(&cwd, &[reference(&bad)]);

            assert!(matches!(result, Err(AdapterError::InvalidRequest(_))));
        }

        assert!(ReferenceGuard::new(&cwd, &[]).unwrap().roots().is_empty());
    }
}

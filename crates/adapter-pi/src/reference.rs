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

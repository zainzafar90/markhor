use std::io;
use std::path::{Path, PathBuf};

use markhor_contract::adapter::AdapterError;
use markhor_contract::project::ReferenceDir;

use crate::reference_resolve::resolved;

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

    /* Err: inspection failed; callers must deny */
    pub fn guarded_root(&self, raw: &str) -> io::Result<Option<&Path>> {
        if self.roots.is_empty() || raw.is_empty() {
            return Ok(None);
        }

        let target = resolved(&self.cwd.join(raw))?;

        Ok(self
            .roots
            .iter()
            .find(|root| target.starts_with(root))
            .map(PathBuf::as_path))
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

    if root.to_str().is_none() {
        return Err(AdapterError::InvalidRequest(format!(
            "reference folder path is not UTF-8: {path}"
        )));
    }

    Ok(root)
}

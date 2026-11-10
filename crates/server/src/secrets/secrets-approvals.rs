use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::access::private_file::{
    lock_private, lock_private_shared_within, read_private_json, write_private_json,
};

const FILE: &str = "project-env-approvals.json";
/* a paused approve must not hang lookups */
const LOCK_WAIT: Duration = Duration::from_secs(2);
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/* set once at server start */
pub fn use_data_dir(dir: &Path) {
    DATA_DIR.get_or_init(|| dir.to_path_buf());
}

pub fn data_dir() -> Result<&'static Path, String> {
    DATA_DIR
        .get()
        .map(PathBuf::as_path)
        .ok_or_else(|| "the data folder is not known, so project env cannot be approved".to_owned())
}

/* sorted names and values; any edit changes it */
pub fn digest(entries: &[(String, String)]) -> String {
    let mut sorted: Vec<&(String, String)> = entries.iter().collect();

    sorted.sort();

    let mut hash = Sha256::new();

    for (name, value) in sorted {
        hash.update(format!("{name}\0{value}\n"));
    }

    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn canonical(root: &str) -> Result<String, String> {
    std::fs::canonicalize(root)
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| format!("project folder {root:.80}: {error}"))
}

type Approvals = BTreeMap<String, String>;

/* corrupt file errors, never approves */
pub fn is_approved(dir: &Path, root: &str, entries: &[(String, String)]) -> Result<bool, String> {
    let path = dir.join(FILE);
    let _lock = lock_private_shared_within(&path, LOCK_WAIT)?;
    let approvals: Approvals = read_private_json(&path)?.unwrap_or_default();

    Ok(approvals.get(&canonical(root)?) == Some(&digest(entries)))
}

pub fn approve(dir: &Path, root: &str, entries: &[(String, String)]) -> Result<(), String> {
    change(dir, |approvals| {
        approvals.insert(canonical(root)?, digest(entries));

        Ok(true)
    })
    .map(|_| ())
}

/* false when nothing was approved */
pub fn revoke(dir: &Path, root: &str) -> Result<bool, String> {
    change(dir, |approvals| {
        Ok(approvals.remove(&canonical(root)?).is_some())
    })
}

fn change(
    dir: &Path,
    edit: impl FnOnce(&mut Approvals) -> Result<bool, String>,
) -> Result<bool, String> {
    let path = dir.join(FILE);
    let _lock = lock_private(&path)?;
    let mut approvals: Approvals = read_private_json(&path)?.unwrap_or_default();
    let changed = edit(&mut approvals)?;

    if changed {
        write_private_json(&path, &approvals)?;
    }

    Ok(changed)
}

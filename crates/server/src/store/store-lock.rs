use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

use crate::maintenance::listen::clear_listen;

const LOCK_FILE: &str = "markhor.lock";

/* flock; OS releases it when the process dies */
pub struct DataDirLock {
    _file: File,
}

pub fn lock_data_dir(data_dir: &Path) -> Result<DataDirLock, String> {
    let path = data_dir.join(LOCK_FILE);
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| format!("cannot open lock file {}: {error}", path.display()))?;

    match file.try_lock() {
        Ok(()) => clear_listen(data_dir).map(|()| DataDirLock { _file: file }),
        Err(TryLockError::WouldBlock) => Err(format!(
            "another markhor server already owns the data folder {}",
            data_dir.display()
        )),
        Err(TryLockError::Error(error)) => Err(format!("cannot lock {}: {error}", path.display())),
    }
}

/* read-only probe; never creates the lock file */
pub fn server_owns(data_dir: &Path) -> Result<bool, String> {
    let path = data_dir.join(LOCK_FILE);
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("cannot open lock file {}: {error}", path.display())),
    };

    match file.try_lock_shared() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(format!("cannot probe {}: {error}", path.display())),
    }
}

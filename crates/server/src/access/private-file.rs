use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;

/* holds an exclusive flock until dropped */
pub struct PrivateLock {
    _file: File,
}

/* None when the file does not exist yet */
pub fn read_private_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot stat {}: {error}", path.display())),
    };

    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(format!(
            "{} must be mode 0600; refusing to use it",
            path.display()
        ));
    }

    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;

    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| format!("{} is not valid: {error}", path.display()))
}

/* temp then rename, so readers never see half */
pub fn write_private_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let temp = sibling(path, "tmp");
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("cannot encode {}: {error}", path.display()))?;
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&temp)
        .map_err(|error| format!("cannot create {}: {error}", temp.display()))?;

    file.set_permissions(fs::Permissions::from_mode(0o600))
        .and_then(|()| file.write_all(text.as_bytes()))
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&temp, path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn lock_private(path: &Path) -> Result<PrivateLock, String> {
    lock_file(path, Hold::Exclusive)
}

/* readers share; writers via lock_private wait for them */
pub fn lock_private_shared(path: &Path) -> Result<PrivateLock, String> {
    lock_file(path, Hold::Shared)
}

pub fn lock_private_shared_within(path: &Path, wait: Duration) -> Result<PrivateLock, String> {
    let (file, lock_path) = open_lock(path)?;
    let deadline = Instant::now() + wait;

    loop {
        match file.try_lock_shared() {
            Ok(()) => return Ok(PrivateLock { _file: file }),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(LOCK_RETRY);
            }
            Err(TryLockError::WouldBlock) => {
                return Err(format!(
                    "{} stayed locked for {wait:?}",
                    lock_path.display()
                ));
            }
            Err(TryLockError::Error(error)) => {
                return Err(format!("cannot lock {}: {error}", lock_path.display()));
            }
        }
    }
}

const LOCK_RETRY: Duration = Duration::from_millis(20);

enum Hold {
    Shared,
    Exclusive,
}

fn lock_file(path: &Path, hold: Hold) -> Result<PrivateLock, String> {
    let (file, lock_path) = open_lock(path)?;
    let locked = match hold {
        Hold::Shared => file.lock_shared(),
        Hold::Exclusive => file.lock(),
    };

    locked.map_err(|error| format!("cannot lock {}: {error}", lock_path.display()))?;

    Ok(PrivateLock { _file: file })
}

fn open_lock(path: &Path) -> Result<(File, PathBuf), String> {
    let lock_path = sibling(path, "lock");
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(&lock_path)
        .map_err(|error| format!("cannot open {}: {error}", lock_path.display()))?;

    Ok((file, lock_path))
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();

    name.push(format!(".{suffix}"));
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn written_file_is_private_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("peers.json");
        let _lock = lock_private(&path).unwrap();

        assert_eq!(read_private_json::<Vec<u8>>(&path).unwrap(), None);

        write_private_json(&path, &vec![1u8, 2]).unwrap();

        let mode = fs::metadata(&path).unwrap().permissions().mode();

        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(read_private_json(&path).unwrap(), Some(vec![1u8, 2]));
    }

    #[test]
    fn readable_file_is_refused_not_trusted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("devices.json");

        fs::write(&path, "[]").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        assert!(read_private_json::<Vec<u8>>(&path).is_err());
    }
}

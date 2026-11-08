use std::io::{ErrorKind, Write};
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::ffi::ffi_error::CoreError;

fn storage(what: &str, error: &std::io::Error) -> CoreError {
    CoreError::Storage {
        transient: true,
        reason: format!("{what}: {}", error.kind()),
    }
}

/* only a missing file means nothing saved */
pub fn read_json<T: DeserializeOwned>(dir: &str, file: &str) -> Result<Option<T>, CoreError> {
    let text = match std::fs::read_to_string(Path::new(dir).join(file)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(storage(file, &error)),
    };

    serde_json::from_str(&text)
        .map(Some)
        .map_err(|_| CoreError::Storage {
            transient: false,
            reason: format!("{file} is unreadable and was kept"),
        })
}

pub fn write_json<T: Serialize>(dir: &str, file: &str, value: &T) -> Result<(), CoreError> {
    let text = serde_json::to_string(value)
        .map_err(|_| CoreError::internal("a cache file could not be encoded"))?;
    let temp = Path::new(dir).join(format!("{file}.tmp"));

    std::fs::create_dir_all(dir).map_err(|error| storage(file, &error))?;
    synced_write(&temp, text.as_bytes()).map_err(|error| storage(file, &error))?;
    std::fs::rename(&temp, Path::new(dir).join(file)).map_err(|error| {
        let _ = std::fs::remove_file(&temp);

        storage(file, &error)
    })?;

    sync_folder(dir).map_err(|error| storage(file, &error))
}

/* sync bytes before the rename exposes them */
fn synced_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;

    file.write_all(bytes)?;
    file.sync_all()
}

/* the rename itself survives a power loss */
fn sync_folder(dir: &str) -> std::io::Result<()> {
    std::fs::File::open(dir)?.sync_all()
}

/* kept beside the original name, never deleted here */
pub fn set_aside(dir: &str, file: &str, aside: &str) -> Result<(), CoreError> {
    let folder = Path::new(dir);

    std::fs::rename(folder.join(file), folder.join(aside))
        .map_err(|error| storage(file, &error))?;

    sync_folder(dir).map_err(|error| storage(file, &error))
}

/* temp file goes too; failed writes leave one */
pub fn remove(dir: &str, file: &str) -> Result<(), CoreError> {
    for name in [file.to_owned(), format!("{file}.tmp")] {
        match std::fs::remove_file(Path::new(dir).join(&name)) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(storage(&name, &error)),
        }
    }

    Ok(())
}

/* a cleanup failing after the claim spends the code */
pub fn prove_removable(dir: &str) -> Result<(), CoreError> {
    let probe = Path::new(dir).join("claim-probe.tmp");

    std::fs::create_dir_all(dir).map_err(|error| storage("claim-probe.tmp", &error))?;
    synced_write(&probe, b"").map_err(|error| storage("claim-probe.tmp", &error))?;
    std::fs::remove_file(&probe).map_err(|error| storage("claim-probe.tmp", &error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_replaces_the_file_and_leaves_no_temp() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_str().unwrap();

        write_json(path, "a.json", &vec![1u8]).unwrap();
        write_json(path, "a.json", &vec![2u8]).unwrap();

        assert_eq!(read_json::<Vec<u8>>(path, "a.json").unwrap(), Some(vec![2]));
        assert!(!dir.path().join("a.json.tmp").exists());
    }

    #[test]
    fn missing_is_none_but_a_corrupt_file_is_an_error_and_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_str().unwrap();

        assert_eq!(read_json::<Vec<u8>>(path, "a.json").unwrap(), None);
        std::fs::write(dir.path().join("a.json"), "{not json").unwrap();
        assert!(read_json::<Vec<u8>>(path, "a.json").is_err());
        assert!(dir.path().join("a.json").exists());
    }
}

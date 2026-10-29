use std::io::ErrorKind;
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

/* only a missing file is "nothing saved"; anything else keeps the file */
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
    std::fs::write(&temp, text).map_err(|error| storage(file, &error))?;
    std::fs::rename(&temp, Path::new(dir).join(file)).map_err(|error| {
        let _ = std::fs::remove_file(&temp);

        storage(file, &error)
    })
}

/* the temp file goes too: a failed write can leave one behind */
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

#[cfg(test)]
mod tests {
    use super::*;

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

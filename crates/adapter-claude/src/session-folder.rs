use std::path::{Path, PathBuf};

use markhor_contract::session_store::{SessionError, same_folder};

pub fn verify_folder(recorded: Option<&str>, folders: &[PathBuf]) -> Result<(), SessionError> {
    let cwd = recorded
        .filter(|cwd| Path::new(cwd).is_absolute())
        .ok_or_else(|| SessionError::Unreadable("no recorded absolute folder".to_owned()))?;

    if !same_folder(cwd, folders) {
        return Err(SessionError::OtherFolder(cwd.to_owned()));
    }

    std::fs::canonicalize(cwd).map_err(|error| {
        SessionError::Unreadable(format!("cannot verify recorded folder: {}", error.kind()))
    })?;

    Ok(())
}

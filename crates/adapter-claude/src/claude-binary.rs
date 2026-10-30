use std::ffi::OsString;
use std::path::{Path, PathBuf};

use markhor_contract::adapter::AdapterError;

pub const BINARY_ENV: &str = "MARKHOR_CLAUDE_BIN";

const DEFAULT_BINARY: &str = "claude";

pub fn configured_binary(explicit: Option<PathBuf>, env_value: Option<OsString>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }

    match env_value {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(DEFAULT_BINARY),
    }
}

pub fn resolve_binary(binary: &Path, path_env: Option<OsString>) -> Result<PathBuf, AdapterError> {
    let missing = || AdapterError::BinaryNotFound(binary.display().to_string());

    if binary.components().count() > 1 {
        return is_executable(binary)
            .then(|| binary.to_path_buf())
            .ok_or_else(missing);
    }

    let dirs = path_env.ok_or_else(missing)?;

    std::env::split_paths(&dirs)
        .map(|dir| dir.join(binary))
        .find(|candidate| is_executable(candidate))
        .ok_or_else(missing)
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_binary_beats_env_and_default() {
        let explicit = configured_binary(Some("/opt/claude".into()), Some("/env/claude".into()));
        let from_env = configured_binary(None, Some("/env/claude".into()));
        let fallback = configured_binary(None, Some(OsString::new()));

        assert_eq!(explicit, PathBuf::from("/opt/claude"));
        assert_eq!(from_env, PathBuf::from("/env/claude"));
        assert_eq!(fallback, PathBuf::from("claude"));
    }

    #[test]
    fn bare_names_resolve_on_path_only() {
        let found = resolve_binary(Path::new("sh"), Some("/nonexistent:/bin".into()));
        let missing = resolve_binary(Path::new("sh"), None);

        assert_eq!(found.unwrap(), PathBuf::from("/bin/sh"));
        assert!(matches!(missing, Err(AdapterError::BinaryNotFound(_))));
    }
}

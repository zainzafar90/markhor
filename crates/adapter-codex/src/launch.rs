use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::Command;
use zenro_contract::adapter::{AdapterError, TurnRequest};

pub const BINARY_ENV: &str = "ZENRO_CODEX_BIN";

const DEFAULT_BINARY: &str = "codex";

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

/* Codex picks the id unless resuming */
pub fn validate_request(request: &TurnRequest) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if request.resume && uuid::Uuid::parse_str(&request.native_session_id.0).is_err() {
        return invalid("resumed thread id must be a UUID");
    }

    if request.text.trim().is_empty() {
        return invalid("turn text is empty");
    }

    if !Path::new(&request.cwd).is_dir() {
        return invalid("cwd is not an existing directory");
    }

    if request
        .model
        .as_deref()
        .is_some_and(|model| model.trim().is_empty())
    {
        return invalid("model name is empty");
    }

    Ok(())
}

pub fn turn_command(binary: &Path, request: &TurnRequest) -> Command {
    let mut command = Command::new(binary);

    command
        .arg("app-server")
        .current_dir(&request.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use zenro_contract::ids::{NativeSessionId, RunId};

    fn request(resume: bool, session: &str) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            cwd: "/".into(),
            text: "hi".into(),
            model: None,
            native_session_id: NativeSessionId(session.into()),
            resume,
        }
    }

    #[test]
    fn explicit_binary_beats_env_and_default() {
        let explicit = configured_binary(Some("/opt/codex".into()), Some("/env/codex".into()));
        let from_env = configured_binary(None, Some("/env/codex".into()));
        let fallback = configured_binary(None, Some(OsString::new()));

        assert_eq!(explicit, PathBuf::from("/opt/codex"));
        assert_eq!(from_env, PathBuf::from("/env/codex"));
        assert_eq!(fallback, PathBuf::from("codex"));
    }

    #[test]
    fn bare_names_resolve_on_path_only() {
        let found = resolve_binary(Path::new("sh"), Some("/nonexistent:/bin".into()));
        let missing = resolve_binary(Path::new("sh"), None);

        assert_eq!(found.unwrap(), PathBuf::from("/bin/sh"));
        assert!(matches!(missing, Err(AdapterError::BinaryNotFound(_))));
    }

    #[test]
    fn only_a_resumed_thread_id_must_be_a_uuid() {
        let fresh = validate_request(&request(false, "zenro-picked"));
        let resumed = validate_request(&request(true, "zenro-picked"));

        assert!(fresh.is_ok());
        assert!(matches!(resumed, Err(AdapterError::InvalidRequest(_))));
    }
}

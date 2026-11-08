use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use serde_json::{Value, json};
use tokio::process::Command;

use crate::reference_shell::validate_references;
use crate::turn_controls::validate_controls;

pub const BINARY_ENV: &str = "MARKHOR_OPENCODE_BIN";

const DEFAULT_BINARY: &str = "opencode";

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

/* ids go into URL paths */
pub fn is_native_id(id: &str, prefix: &str) -> bool {
    id.len() > prefix.len()
        && id.len() <= 128
        && id.starts_with(prefix)
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/* "provider/model"; the model part may contain slashes */
pub fn model_ref(model: &str) -> Option<Value> {
    let (provider, id) = model.split_once('/')?;

    let valid = !provider.is_empty() && !id.is_empty() && !model.chars().any(char::is_control);

    valid.then(|| json!({ "providerID": provider, "id": id }))
}

pub fn validate_request(request: &TurnRequest) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if request.resume && !is_native_id(&request.native_session_id.0, "ses") {
        return invalid("resumed native session id is not an OpenCode session id");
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
        .is_some_and(|model| model_ref(model).is_none())
    {
        return invalid("model must look like provider/model");
    }

    validate_controls(&request.controls)?;

    validate_references(request)
}

/* port 0: opencode binds, then reports it */
/* exec waits on stdin; eof exits */
pub fn serve_command(binary: &Path, password: &str, cwd: &str) -> Command {
    let mut command = Command::new("/bin/sh");

    command
        .args(["-c", r#"read -r _ || exit 0; exec "$@" </dev/null"#, "sh"])
        .arg(binary)
        .args(["serve", "--port", "0", "--hostname", "127.0.0.1"])
        .current_dir(cwd)
        .env("OPENCODE_PASSWORD", password)
        .env("OPENCODE_SERVER_PASSWORD", password)
        .env("OPENCODE_CLIENT", "markhor")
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

    #[test]
    fn explicit_binary_beats_env_and_default() {
        let explicit = configured_binary(Some("/opt/oc".into()), Some("/env/oc".into()));
        let from_env = configured_binary(None, Some("/env/oc".into()));
        let fallback = configured_binary(None, Some(OsString::new()));

        assert_eq!(explicit, PathBuf::from("/opt/oc"));
        assert_eq!(from_env, PathBuf::from("/env/oc"));
        assert_eq!(fallback, PathBuf::from("opencode"));
    }

    #[test]
    fn native_ids_and_models_are_checked() {
        assert!(is_native_id("ses_01Abc-9", "ses"));
        assert!(!is_native_id("ses", "ses"));
        assert!(!is_native_id("ses_../../x", "ses"));
        assert!(!is_native_id("per_1", "ses"));

        assert_eq!(
            model_ref("openrouter/anthropic/claude").unwrap(),
            json!({ "providerID": "openrouter", "id": "anthropic/claude" })
        );
        assert_eq!(model_ref("plain"), None);
        assert_eq!(model_ref("/x"), None);
    }
}

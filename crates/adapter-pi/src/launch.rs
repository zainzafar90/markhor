use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::{Child, Command};
use zenro_contract::adapter::{AdapterError, TurnRequest};

use crate::group::ProcessGroup;

pub const BINARY_ENV: &str = "ZENRO_PI_BIN";

const DEFAULT_BINARY: &str = "pi";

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

/* pi's own rule for --session-id */
pub fn valid_session_id(id: &str) -> bool {
    let edges_ok = id.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && id.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());

    edges_ok
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

pub fn validate_request(request: &TurnRequest) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if !valid_session_id(&request.native_session_id.0) {
        return invalid("native session id is not a valid pi session id");
    }

    if request.text.trim().is_empty() {
        return invalid("turn text is empty");
    }

    if !Path::new(&request.cwd).is_dir() {
        return invalid("cwd is not an existing directory");
    }

    let bad_model = request
        .model
        .as_deref()
        .is_some_and(|model| model.trim().is_empty() || model.starts_with('-'));

    if bad_model {
        return invalid("model name is not valid");
    }

    Ok(())
}

/* sub-agents: pi has none built in */
pub fn turn_args(request: &TurnRequest, guard: Option<&Path>) -> Vec<String> {
    let mut args = vec![
        "--mode".to_owned(),
        "rpc".to_owned(),
        "--session-id".to_owned(),
        request.native_session_id.0.clone(),
    ];

    if let Some(model) = &request.model {
        args.extend(["--model".to_owned(), model.clone()]);
    }

    if let Some(guard) = guard {
        args.extend(["--extension".to_owned(), guard.display().to_string()]);
    }

    args
}

/* own group, so the whole tree dies */
pub fn spawn_pi(
    binary: &Path,
    cwd: &str,
    args: &[String],
) -> Result<(Child, ProcessGroup, u32), AdapterError> {
    let mut child = Command::new(binary)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| AdapterError::Spawn(format!("{}: {error}", binary.display())))?;

    let Some(pid) = child.id() else {
        return Err(AdapterError::Spawn("agent exited at spawn".to_owned()));
    };

    match ProcessGroup::from_leader(pid) {
        Ok(group) => Ok((child, group, pid)),
        Err(error) => {
            if let Err(kill_error) = child.start_kill() {
                tracing::warn!(%kill_error, "could not kill unowned pi child");
            }

            Err(AdapterError::Spawn(format!(
                "agent process group unavailable: {error}"
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_binary_beats_env_and_default() {
        let explicit = configured_binary(Some("/opt/pi".into()), Some("/env/pi".into()));
        let from_env = configured_binary(None, Some("/env/pi".into()));
        let fallback = configured_binary(None, Some(OsString::new()));

        assert_eq!(explicit, PathBuf::from("/opt/pi"));
        assert_eq!(from_env, PathBuf::from("/env/pi"));
        assert_eq!(fallback, PathBuf::from("pi"));
    }

    #[test]
    fn session_ids_follow_pi_rules() {
        assert!(valid_session_id("0190f0a0-0000-7000-8000-000000000001"));
        assert!(valid_session_id("a.b_c"));

        for bad in ["", "-a", "a-", "a/b", "--session", "a b"] {
            assert!(!valid_session_id(bad), "{bad}");
        }
    }
}

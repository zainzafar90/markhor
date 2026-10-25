use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::json;
use tokio::process::Command;
use zenro_contract::adapter::{AdapterError, TurnRequest};
use zenro_contract::chat_settings::Subagents;

use crate::model_arg::{model_arg, startup_model_set};
use crate::reference::ReferenceGuard;

pub const BINARY_ENV: &str = "ZENRO_CLAUDE_BIN";

const DEFAULT_BINARY: &str = "claude";

/* nested Claude markers change CLI behaviour */
const NESTED_MARKERS: [&str; 4] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SSE_PORT",
    "CLAUDE_AGENT_SDK_VERSION",
];

/* Agent is the 2.1.310 name; Task its alias */
pub const SUBAGENT_TOOLS: [&str; 2] = ["Agent", "Task"];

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

pub fn validate_request(request: &TurnRequest) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if uuid::Uuid::parse_str(&request.native_session_id.0).is_err() {
        return invalid("native session id must be a UUID");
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
        .is_some_and(|model| model.is_empty() || model.starts_with('-'));

    if bad_model {
        return invalid("model name is not valid");
    }

    Ok(())
}

pub fn turn_args(request: &TurnRequest, roots: &[PathBuf]) -> Vec<String> {
    let mut args: Vec<String> = [
        "-p",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--permission-mode",
        "default",
        "--permission-prompt-tool",
        "stdio",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    let session_flag = if request.resume {
        "--resume"
    } else {
        "--session-id"
    };

    args.push(session_flag.to_owned());
    args.push(request.native_session_id.0.clone());

    if let Some(model) = model_arg(request, startup_model_set()) {
        args.push("--model".to_owned());
        args.push(model.to_owned());
    }

    args.extend(permission_args(roots, request.subagents));

    args
}

/* deny rules beat any allow rule */
fn permission_args(roots: &[PathBuf], subagents: Subagents) -> Vec<String> {
    let mut args = Vec::new();
    let mut deny = Vec::new();

    for root in roots {
        let root = root.display().to_string();

        deny.push(format!("Edit(/{root}/**)"));
        args.push("--add-dir".to_owned());
        args.push(root);
    }

    if subagents == Subagents::Off {
        deny.extend(SUBAGENT_TOOLS.map(str::to_owned));
    }

    if deny.is_empty() {
        return args;
    }

    args.push("--settings".to_owned());
    args.push(json!({ "permissions": { "deny": deny } }).to_string());

    args
}

pub fn turn_command(binary: &Path, request: &TurnRequest, guard: &ReferenceGuard) -> Command {
    let mut command = Command::new(binary);

    command
        .args(turn_args(request, guard.roots()))
        .current_dir(&request.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    for marker in NESTED_MARKERS {
        command.env_remove(marker);
    }

    command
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

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::{Child, Command};
use zenro_contract::adapter::{AdapterError, TurnRequest};
use zenro_contract::chat_settings::Subagents;

use crate::group::ProcessGroup;
use crate::turn_input::check_images;
use crate::turn_policy::validate_controls;

pub const BINARY_ENV: &str = "ZENRO_CODEX_BIN";

const DEFAULT_BINARY: &str = "codex";

pub const APP_SERVER: [&str; 1] = ["app-server"];

/* 0.164: v2 ignores agents.enabled; disable all three */
const NO_SUBAGENTS: [&str; 7] = [
    "app-server",
    "-c",
    "agents.enabled=false",
    "--disable",
    "multi_agent",
    "--disable",
    "multi_agent_v2",
];

pub fn app_server_args(subagents: Subagents) -> &'static [&'static str] {
    match subagents {
        Subagents::On => &APP_SERVER,
        Subagents::Off => &NO_SUBAGENTS,
    }
}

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

    check_images(&request.images)?;

    validate_controls(&request.controls)
}

/* own group, so the whole tree dies */
pub fn spawn_app_server(
    binary: &Path,
    cwd: &str,
    args: &[&str],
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
                tracing::warn!(%kill_error, "could not kill unowned codex child");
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
    use zenro_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
    use zenro_contract::chat_settings::Subagents;
    use zenro_contract::ids::{NativeSessionId, RunId};

    fn request(resume: bool, session: &str) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: zenro_contract::ids::ConversationId::new_v7(),
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
            cwd: "/".into(),
            text: "hi".into(),
            images: Vec::new(),
            model: None,
            native_session_id: NativeSessionId(session.into()),
            resume,
            references: Vec::new(),
            subagents: Subagents::On,
            controls: TurnControls {
                permission_mode: PermissionMode::Ask,
                plan: PlanMode::Off,
                effort: None,
            },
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

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use markhor_contract::account::config_env_var;
use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::agent_mcp::ORIGIN_VAR;
use markhor_contract::harness::Harness;
use tokio::process::Command;

use crate::control_args::validate_controls;
use crate::group::ProcessGroup;

pub const BINARY_ENV: &str = "MARKHOR_CURSOR_BIN";

/* the install names, in order of preference */
const BINARIES: [&str; 2] = ["cursor-agent", "agent"];

/* larger prompts go on stdin: one argv string has a size limit */
pub const ARG_PROMPT_MAX: usize = 100_000;

pub fn configured_binary(
    explicit: Option<PathBuf>,
    env_value: Option<OsString>,
) -> Option<PathBuf> {
    explicit.or_else(|| {
        env_value
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
}

pub fn resolve_binary(
    configured: Option<&Path>,
    path_env: Option<OsString>,
) -> Result<PathBuf, AdapterError> {
    if let Some(binary) = configured {
        return find(binary, path_env.as_deref())
            .ok_or_else(|| AdapterError::BinaryNotFound(binary.display().to_string()));
    }

    BINARIES
        .iter()
        .find_map(|name| find(Path::new(name), path_env.as_deref()))
        .ok_or_else(|| AdapterError::BinaryNotFound(BINARIES.join(" or ")))
}

fn find(binary: &Path, path_env: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    if binary.components().count() > 1 {
        return is_executable(binary).then(|| binary.to_path_buf());
    }

    std::env::split_paths(path_env?)
        .map(|dir| dir.join(binary))
        .find(|candidate| is_executable(candidate))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/* an id goes into argv: letters, digits, dash, underscore */
pub fn valid_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

pub fn validate_request(request: &TurnRequest) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if request.resume && !valid_session_id(&request.native_session_id.0) {
        return invalid("native session id is not a valid cursor chat id");
    }

    if request.text.trim().is_empty() {
        return invalid("turn text is empty");
    }

    if !request.images.is_empty() {
        return invalid("cursor-agent print mode takes no images; send them as files");
    }

    if !Path::new(&request.cwd).is_dir() {
        return invalid("cwd is not an existing directory");
    }

    let bad_model = request.model.as_deref().is_some_and(|model| {
        model.trim().is_empty() || model.starts_with('-') || model.chars().any(char::is_control)
    });

    if bad_model {
        return invalid("model name is not valid");
    }

    validate_controls(&request.controls)
}

/* the prompt rides last, after --, unless it is large */
pub fn turn_args(request: &TurnRequest) -> Vec<String> {
    let mut args = ["-p", "--output-format", "stream-json", "--force"]
        .map(str::to_owned)
        .to_vec();

    if let Some(model) = &request.model {
        args.extend(["--model".to_owned(), model.clone()]);
    }

    if request.resume {
        args.push(format!("--resume={}", request.native_session_id.0));
    }

    if request.text.len() <= ARG_PROMPT_MAX {
        args.extend(["--".to_owned(), request.text.clone()]);
    }

    args
}

/* origin: the chat marker for previews */
pub fn cursor_command(binary: &Path, request: &TurnRequest, args: &[String]) -> Command {
    let mut command = Command::new(binary);
    let stdin = match request.text.len() <= ARG_PROMPT_MAX {
        true => Stdio::null(),
        false => Stdio::piped(),
    };

    command
        .args(args)
        .current_dir(&request.cwd)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);

    if let Some(origin) = &request.spawn.origin {
        command.env(ORIGIN_VAR, origin);
    }

    if let (Some(dir), Some(var)) = (&request.spawn.config_dir, config_env_var(Harness::Cursor)) {
        command.env(var, dir);
    }

    command
}

/* own group, so the whole tree dies */
pub fn spawn_cursor(
    binary: &Path,
    request: &TurnRequest,
    args: &[String],
) -> Result<ProcessGroup, AdapterError> {
    let child = cursor_command(binary, request, args)
        .spawn()
        .map_err(|error| AdapterError::Spawn(format!("{}: {error}", binary.display())))?;

    ProcessGroup::new(child)
        .map_err(|error| AdapterError::Spawn(format!("agent process group unavailable: {error}")))
}

#[cfg(test)]
#[path = "launch-tests.rs"]
mod tests;

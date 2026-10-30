use std::ffi::OsString;
use std::path::{Path, PathBuf};

use markhor_contract::adapter::{AdapterError, TurnRequest};

use crate::control_args::{mode_args, validate_controls};

pub const BINARY_ENV: &str = "MARKHOR_CURSOR_BIN";

/* the install names, in order of preference */
const BINARIES: [&str; 2] = ["cursor-agent", "agent"];

/* shown to the user as the run's error */
pub const REFERENCES_REFUSED: &str = "Cursor cannot keep reference folders read-only, so this chat did not run. Remove the project's reference folders or use another agent.";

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

    if !request.references.is_empty() {
        return invalid(REFERENCES_REFUSED);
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

/* the prompt rides stdin: argv shows in process listings */
pub fn turn_args(request: &TurnRequest) -> Vec<String> {
    let mut args = ["-p", "--output-format", "stream-json"]
        .map(str::to_owned)
        .to_vec();

    args.extend(
        mode_args(request.controls.plan)
            .iter()
            .map(|arg| (*arg).to_owned()),
    );

    if let Some(model) = &request.model {
        args.extend(["--model".to_owned(), model.clone()]);
    }

    if request.resume {
        args.push(format!("--resume={}", request.native_session_id.0));
    }

    args
}

#[cfg(test)]
#[path = "launch-tests.rs"]
mod tests;

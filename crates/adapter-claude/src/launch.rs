use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::json;
use tokio::process::Command;
use zenro_contract::adapter::{AdapterError, TurnRequest};
use zenro_contract::chat_settings::Subagents;

use crate::configured_model::native_configured_model;
use crate::control_args::{control_args, validate_controls};
use crate::model_arg::model_arg;
use crate::reference::ReferenceGuard;

/* nested Claude markers change CLI behaviour */
const NESTED_MARKERS: [&str; 4] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SSE_PORT",
    "CLAUDE_AGENT_SDK_VERSION",
];

/* Agent is the 2.1.310 name; Task its alias */
pub const SUBAGENT_TOOLS: [&str; 2] = ["Agent", "Task"];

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

    validate_controls(&request.controls)
}

pub fn turn_args(
    request: &TurnRequest,
    roots: &[PathBuf],
    config_root: Option<&Path>,
) -> Vec<String> {
    let mut args: Vec<String> = [
        "-p",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    args.extend(control_args(&request.controls));
    args.push("--permission-prompt-tool".to_owned());
    args.push("stdio".to_owned());

    let session_flag = if request.resume {
        "--resume"
    } else {
        "--session-id"
    };

    args.push(session_flag.to_owned());
    args.push(request.native_session_id.0.clone());

    let configured = || native_configured_model(Path::new(&request.cwd), config_root);

    if let Some(model) = model_arg(request, configured) {
        args.push("--model".to_owned());
        args.push(model);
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

pub fn turn_command(
    binary: &Path,
    request: &TurnRequest,
    guard: &ReferenceGuard,
    config_root: Option<&Path>,
) -> Command {
    let mut command = Command::new(binary);

    command
        .args(turn_args(request, guard.roots(), config_root))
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

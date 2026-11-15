use std::path::{Path, PathBuf};
use std::process::Stdio;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use tokio::process::Command;

use crate::agent_process::Agent;
use crate::claude_binary::resolve_binary;
use crate::cli_version::{ThinkingDisplay, refuse_old_cli};
use crate::configured_model::{native_configured_model, native_thinking_shown};
use crate::control_args::{control_args, validate_controls};
use crate::fork_args::fork_args;
use crate::group::ProcessGroup;
use crate::held_child::HeldChild;
use crate::lease::spawn_leased;
use crate::mcp_config::McpConfigFile;
use crate::mcp_connect_env::block_mcp_connect;
use crate::model_arg::model_arg;
use crate::option_settings::option_settings;
use crate::permission_args::permission_args;
use crate::permission_policy::refuse_gated_mode;
use crate::reference::ReferenceGuard;
use crate::refresh_lock::RefreshLock;
use crate::spawn_extras::apply_spawn;

/* ported from T3 Code (MIT): apps/server/src/provider/Drivers/ClaudeHome.ts */
/* host markers make a child impersonate that session */
pub(crate) const NESTED_MARKERS: [&str; 14] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SSE_PORT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_HOST_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_DESKTOP_APP_VERSION",
    "CLAUDE_EFFORT",
    "CLAUDE_PID",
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
    thinking: ThinkingDisplay,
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

    if thinking == ThinkingDisplay::Supported
        && native_thinking_shown(Path::new(&request.cwd), config_root)
    {
        args.push("--thinking-display".to_owned());
        args.push("summarized".to_owned());
    }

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
    args.extend(fork_args(request));

    let configured = || native_configured_model(Path::new(&request.cwd), config_root);

    let model = model_arg(request, configured);
    let settings = option_settings(request.controls.options, model.as_deref());

    if let Some(model) = model {
        args.push("--model".to_owned());
        args.push(model);
    }

    args.extend(permission_args(roots, request.subagents, settings));

    args
}

pub fn turn_command(
    binary: &Path,
    request: &TurnRequest,
    guard: &ReferenceGuard,
    config_root: Option<&Path>,
    mcp_config: Option<&McpConfigFile>,
) -> Command {
    let mut command = Command::new(binary);

    command
        .args(turn_args(
            request,
            guard.roots(),
            config_root,
            ThinkingDisplay::of(binary),
        ))
        .current_dir(&request.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    for marker in NESTED_MARKERS {
        command.env_remove(marker);
    }

    apply_spawn(&mut command, &request.spawn, mcp_config);
    block_mcp_connect(&mut command, request);

    command
}

pub fn spawn_agent(
    configured: &Path,
    request: &TurnRequest,
    config_root: Option<&Path>,
) -> Result<Agent, AdapterError> {
    let guard = ReferenceGuard::new(&request.cwd, &request.references)?;
    /* an account's folder holds its own settings */
    let config_root = request.spawn.config_dir.as_deref().or(config_root);

    refuse_gated_mode(&request.controls, Path::new(&request.cwd), config_root)?;

    let binary = resolve_binary(configured, std::env::var_os("PATH"))?;

    refuse_old_cli(&binary)?;

    let mcp_config = request
        .spawn
        .mcp
        .as_ref()
        .map(McpConfigFile::write)
        .transpose()?;
    let build = || turn_command(&binary, request, &guard, config_root, mcp_config.as_ref());
    let (mut child, lease) = spawn_leased(build, &request.run_id.to_string())
        .map_err(|error| AdapterError::Spawn(format!("{}: {error}", binary.display())))?;

    let refresh = RefreshLock::in_config(config_root);

    match child.id().map(ProcessGroup::from_leader) {
        Some(Ok(group)) => Ok(Agent::Cold {
            child: Box::new(HeldChild::new(child, refresh.clone())),
            group: group
                .with_refresh(refresh)
                .with_files(mcp_config)
                .with_lease(lease),
            guard: Box::new(guard),
        }),
        _ => {
            if let Err(error) = child.start_kill() {
                tracing::warn!(%error, "could not kill unowned claude child");
            }

            Err(AdapterError::Spawn(
                "agent process group unavailable".to_owned(),
            ))
        }
    }
}

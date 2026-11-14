use std::ffi::OsString;

use markhor_contract::adapter::TurnRequest;
use tokio::process::Command;

pub(crate) const BLOCKING_VAR: &str = "MCP_CONNECTION_NONBLOCKING";

/* ported from T3 Code (MIT): ClaudeAdapterV2.ts claudeQueryEnvironment */
/* resumed first request must wait for our tools */
pub(crate) fn blocking_connect(
    request: &TurnRequest,
    explicit: Option<&OsString>,
) -> Option<&'static str> {
    if request.resume && request.spawn.mcp.is_some() && explicit.is_none() {
        return Some("0");
    }

    None
}

fn explicit_value(command: &Command, request: &TurnRequest) -> Option<OsString> {
    let in_project = request
        .spawn
        .env
        .pairs()
        .any(|(name, _)| name == BLOCKING_VAR);

    if in_project {
        return Some(OsString::new());
    }

    let in_command = command
        .as_std()
        .get_envs()
        .any(|(name, _)| name == BLOCKING_VAR);

    if in_command {
        return Some(OsString::new());
    }

    std::env::var_os(BLOCKING_VAR)
}

pub fn block_mcp_connect(command: &mut Command, request: &TurnRequest) {
    let explicit = explicit_value(command, request);

    if let Some(value) = blocking_connect(request, explicit.as_ref()) {
        command.env(BLOCKING_VAR, value);
    }
}

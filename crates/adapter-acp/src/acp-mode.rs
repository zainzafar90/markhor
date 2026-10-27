use std::ffi::OsStr;

use serde_json::json;
use zenro_contract::agent_controls::PermissionMode;

use crate::acp_call::await_response;
use crate::acp_io::Conn;
use crate::acp_session::{Modes, Opened, describe};
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

#[derive(Debug, PartialEq, Eq)]
pub enum ModePlan {
    /* full access: the agent runs as it is */
    Free,
    Hold(String),
    Switch(String),
    /* a mode we cannot vouch for would run past the ceiling */
    Refuse(String),
}

/* from Hermes acp_adapter/server.py; nothing else is verified */
fn native_mode(spec: &AcpAgentSpec, ceiling: PermissionMode) -> Option<&'static str> {
    let hermes = spec.command.file_name() == Some(OsStr::new("hermes"));

    match (hermes, ceiling) {
        (true, PermissionMode::Ask) => Some("default"),
        (true, PermissionMode::AutoAcceptEdits) => Some("accept_edits"),
        _ => None,
    }
}

fn refusal(spec: &AcpAgentSpec, ceiling: PermissionMode, why: &str) -> ModePlan {
    ModePlan::Refuse(format!(
        "{} {why} for {} here. Choose Full access to run it as it is.",
        spec.label,
        ceiling.as_str()
    ))
}

/* the agent's own mode must not allow more than the chat's setting */
pub fn mode_plan(spec: &AcpAgentSpec, ceiling: PermissionMode, modes: Option<&Modes>) -> ModePlan {
    if ceiling == PermissionMode::FullAccess {
        return ModePlan::Free;
    }

    let Some(wanted) = native_mode(spec, ceiling) else {
        return refusal(spec, ceiling, "has no mode Zenro can verify");
    };
    let Some(modes) = modes.filter(|modes| modes.available.iter().any(|id| id == wanted)) else {
        return refusal(spec, ceiling, "did not offer its verified mode");
    };

    match modes.current.as_deref() == Some(wanted) {
        true => ModePlan::Hold(wanted.to_owned()),
        false => ModePlan::Switch(wanted.to_owned()),
    }
}

/* the mode to hold for the whole turn; none under full access */
pub async fn apply_mode(
    conn: &mut Conn,
    spec: &AcpAgentSpec,
    ceiling: PermissionMode,
    opened: &Opened,
    timeouts: &Timeouts,
) -> Result<Option<String>, String> {
    match mode_plan(spec, ceiling, opened.modes.as_ref()) {
        ModePlan::Free => Ok(None),
        ModePlan::Hold(mode) => Ok(Some(mode)),
        ModePlan::Refuse(why) => Err(why),
        ModePlan::Switch(mode) => {
            let params = json!({ "sessionId": opened.session_id, "modeId": mode });
            let id = conn.request("session/set_mode", &params);

            await_response(conn, id, timeouts.set_model, |_, _| {})
                .await
                .map_err(|error| describe("session/set_mode", &error))?;

            Ok(Some(mode))
        }
    }
}

#[cfg(test)]
#[path = "acp-mode-tests.rs"]
mod tests;

use markhor_contract::agent_controls::PermissionMode;
use serde_json::json;

use crate::acp_call::await_response;
use crate::acp_init::AgentCaps;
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

/* the configured preset id and what the agent reports for itself */
fn is_hermes(spec: &AcpAgentSpec, agent_name: Option<&str>) -> bool {
    spec.id.as_str() == "hermes" && agent_name == Some("hermes-agent")
}

/* from Hermes acp_adapter/server.py; nothing else is verified */
fn native_mode(hermes: bool, ceiling: PermissionMode) -> Option<&'static str> {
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
pub fn mode_plan(
    who: (&AcpAgentSpec, Option<&str>),
    ceiling: PermissionMode,
    modes: Option<&Modes>,
) -> ModePlan {
    let spec = who.0;

    if ceiling == PermissionMode::FullAccess {
        return ModePlan::Free;
    }

    let Some(wanted) = native_mode(is_hermes(spec, who.1), ceiling) else {
        return refusal(spec, ceiling, "has no mode Markhor can verify");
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
    (spec, caps): (&AcpAgentSpec, &AgentCaps),
    ceiling: PermissionMode,
    opened: &Opened,
    timeouts: &Timeouts,
) -> Result<Option<String>, String> {
    conn.drain_notes();

    /* an update since the session opened beats what the open reported */
    let mut modes = opened.modes.clone();

    if let (Some(modes), Some(seen)) = (modes.as_mut(), conn.watch.take_mode()) {
        modes.current = Some(seen);
    }

    match mode_plan((spec, caps.agent_name.as_deref()), ceiling, modes.as_ref()) {
        ModePlan::Free => Ok(None),
        ModePlan::Hold(mode) => unchanged(conn, spec, mode),
        ModePlan::Refuse(why) => Err(why),
        ModePlan::Switch(mode) => {
            let params = json!({ "sessionId": opened.session_id, "modeId": mode });
            let id = conn.request("session/set_mode", &params);

            await_response(conn, id, timeouts.set_model, |_, _| {})
                .await
                .map_err(|error| describe("session/set_mode", &error))?;

            unchanged(conn, spec, mode)
        }
    }
}

/* the last check before the prompt: no update since may have left the mode */
fn unchanged(conn: &mut Conn, spec: &AcpAgentSpec, mode: String) -> Result<Option<String>, String> {
    conn.drain_notes();

    match conn.watch.take_mode() {
        Some(seen) if seen != mode => Err(format!(
            "{} moved itself to mode {seen} before the turn started; nothing was sent.",
            spec.label
        )),
        _ => Ok(Some(mode)),
    }
}

#[cfg(test)]
#[path = "acp-mode-tests.rs"]
mod tests;

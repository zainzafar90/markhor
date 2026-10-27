use serde_json::json;
use zenro_contract::agent_controls::PermissionMode;

use crate::acp_call::await_response;
use crate::acp_io::Conn;
use crate::acp_session::{Modes, Opened, describe};
use crate::acp_timeouts::Timeouts;

/* modes that ask before any tool runs, safest first */
const ASKING: [&str; 12] = [
    "default",
    "ask",
    "normal",
    "manual",
    "approve",
    "plan",
    "read-only",
    "readonly",
    "read_only",
    "chat",
    "architect",
    "review",
];
const EDITING: [&str; 5] = [
    "acceptedits",
    "accept_edits",
    "accept-edits",
    "autoedit",
    "auto-edit",
];
const AUTONOMOUS: [&str; 3] = ["auto", "dontask", "smart_approve"];

#[derive(Debug, PartialEq, Eq)]
pub enum ModePlan {
    Keep,
    Switch(String),
    /* a mode we cannot vouch for would run past the ceiling */
    Refuse(String),
}

fn kind(id: &str) -> String {
    let last = id.rsplit(['/', '#']).next().unwrap_or(id);

    last.trim().to_ascii_lowercase()
}

fn within(ceiling: PermissionMode, id: &str) -> bool {
    let id = kind(id);
    let named = |list: &[&str]| list.contains(&id.as_str());

    match ceiling {
        PermissionMode::FullAccess => true,
        PermissionMode::Auto => named(&ASKING) || named(&EDITING) || named(&AUTONOMOUS),
        PermissionMode::AutoAcceptEdits => named(&ASKING) || named(&EDITING),
        PermissionMode::Ask => named(&ASKING),
    }
}

/* the agent's own mode must not allow more than the chat's setting */
pub fn mode_plan(ceiling: PermissionMode, modes: Option<&Modes>) -> ModePlan {
    let Some(modes) = modes.filter(|_| ceiling != PermissionMode::FullAccess) else {
        return ModePlan::Keep;
    };

    if modes
        .current
        .as_deref()
        .is_some_and(|id| within(ceiling, id))
    {
        return ModePlan::Keep;
    }

    let safest = ASKING
        .iter()
        .find_map(|name| modes.available.iter().find(|id| kind(id) == *name))
        .or_else(|| modes.available.iter().find(|id| within(ceiling, id)));

    match safest {
        Some(id) => ModePlan::Switch(id.clone()),
        None => ModePlan::Refuse(
            "The agent runs in a mode that may act without asking, and offers none that asks. \
             Choose Full access to run it as it is."
                .to_owned(),
        ),
    }
}

pub async fn apply_mode(
    conn: &mut Conn,
    ceiling: PermissionMode,
    opened: &Opened,
    timeouts: &Timeouts,
) -> Result<(), String> {
    match mode_plan(ceiling, opened.modes.as_ref()) {
        ModePlan::Keep => Ok(()),
        ModePlan::Refuse(why) => Err(why),
        ModePlan::Switch(mode) => {
            let params = json!({ "sessionId": opened.session_id, "modeId": mode });
            let id = conn.request("session/set_mode", &params);

            await_response(conn, id, timeouts.set_model, |_, _| {})
                .await
                .map(|_| ())
                .map_err(|error| describe("session/set_mode", &error))
        }
    }
}

#[cfg(test)]
#[path = "acp-mode-tests.rs"]
mod tests;

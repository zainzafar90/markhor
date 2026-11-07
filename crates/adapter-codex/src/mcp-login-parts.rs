use std::path::Path;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::McpServerState;
use serde_json::{Value, json};

use super::{LOGIN_SECS, MAX_NAME};
use crate::mcp_list::mcp_list_events;
use crate::wire::text_at;

pub(super) fn checked_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > MAX_NAME || name.chars().any(char::is_control) {
        return Err("not a usable MCP server name".to_owned());
    }

    Ok(())
}

pub(super) fn authorization_url(result: &Value) -> Result<String, String> {
    let url = text_at(result, "/authorizationUrl");

    if url.is_empty() {
        return Err("codex returned no sign-in URL".to_owned());
    }

    Ok(url.to_owned())
}

/* a thread selects its own config; none: global */
pub(super) fn login_params(server: &str, thread: Option<&str>) -> Value {
    let mut params = json!({ "name": server, "timeoutSecs": LOGIN_SECS });

    if let Some(thread) = thread {
        params["threadId"] = Value::String(thread.to_owned());
    }

    params
}

/* the thread must be loaded in this process */
pub(super) fn resume_params(thread: &str, cwd: &Path) -> Value {
    json!({ "threadId": thread, "cwd": cwd, "excludeTurns": true })
}

pub(super) fn states_of(result: &Value) -> Vec<McpServerState> {
    mcp_list_events(result)
        .into_iter()
        .filter_map(|event| match event {
            AdapterEvent::McpServer(state) => Some(state),
            _ => None,
        })
        .collect()
}

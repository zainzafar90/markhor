/* ported from T3 Code (MIT): packages/effect-acp/src/client.ts */
use serde_json::{Value, json};

pub const PROTOCOL_VERSION: u64 = 1;

/* fs and terminal stay declined */
pub fn initialize_params() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "clientInfo": { "name": "markhor", "title": "Markhor", "version": env!("CARGO_PKG_VERSION") },
        "clientCapabilities": {
            "fs": { "readTextFile": false, "writeTextFile": false },
            "terminal": false,
            "auth": { "terminal": true },
        },
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthMethod {
    pub id: String,
    pub name: String,
    pub terminal_args: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentCaps {
    pub load_session: bool,
    pub resume: bool,
    pub close: bool,
    pub image: bool,
    pub auth_methods: Vec<AuthMethod>,
    /* agentInfo.name, as the agent reports itself */
    pub agent_name: Option<String>,
}

pub fn parse_init(result: &Value) -> Result<AgentCaps, String> {
    let version = result.get("protocolVersion").and_then(Value::as_u64);

    if version != Some(PROTOCOL_VERSION) && !has_v1_shape(result) {
        return Err(format!(
            "the agent speaks ACP version {}, Markhor speaks {PROTOCOL_VERSION}",
            version.map_or_else(|| "unknown".to_owned(), |v| v.to_string())
        ));
    }

    let caps = result.get("agentCapabilities").unwrap_or(&Value::Null);
    let flag = |value: Option<&Value>| value.and_then(Value::as_bool) == Some(true);

    Ok(AgentCaps {
        load_session: flag(caps.get("loadSession")),
        resume: caps
            .pointer("/sessionCapabilities/resume")
            .is_some_and(|resume| !resume.is_null()),
        close: caps
            .pointer("/sessionCapabilities/close")
            .is_some_and(|close| !close.is_null()),
        image: flag(caps.pointer("/promptCapabilities/image")),
        auth_methods: auth_methods(result),
        agent_name: result
            .pointer("/agentInfo/name")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

/* Antigravity says version 2 with the v1 shape */
fn has_v1_shape(result: &Value) -> bool {
    result.get("info").is_none()
        && (result.get("agentInfo").is_some() || result.get("agentCapabilities").is_some())
}

fn auth_methods(result: &Value) -> Vec<AuthMethod> {
    let methods = result.get("authMethods").and_then(Value::as_array);

    methods
        .into_iter()
        .flatten()
        .filter_map(|method| {
            let id = method.get("id").and_then(Value::as_str)?;
            let name = method.get("name").and_then(Value::as_str).unwrap_or(id);
            let terminal = method.get("type").and_then(Value::as_str) == Some("terminal");

            Some(AuthMethod {
                id: id.to_owned(),
                name: name.to_owned(),
                terminal_args: terminal.then(|| string_list(method.get("args"))),
            })
        })
        .collect()
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
#[path = "acp-init-tests.rs"]
mod tests;

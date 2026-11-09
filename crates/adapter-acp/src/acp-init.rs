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
    /* why the method's variables are refused */
    pub terminal_env: Result<Vec<(String, String)>, String>,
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
    pub agent_version: Option<String>,
    /* initialize modes and models, kept on idle load */
    pub idle_load: Value,
}

impl AgentCaps {
    pub fn advertises_models(&self) -> bool {
        self.idle_load.get("models").is_some()
    }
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
        agent_version: result
            .pointer("/agentInfo/version")
            .and_then(Value::as_str)
            .map(str::to_owned),
        idle_load: idle_load_state(result),
    })
}

fn idle_load_state(result: &Value) -> Value {
    let meta = result.get("_meta").unwrap_or(&Value::Null);
    let mut state = serde_json::Map::new();

    for (from, to) in [("modeState", "modes"), ("modelState", "models")] {
        if let Some(found) = meta.get(from).filter(|found| found.is_object()) {
            state.insert(to.to_owned(), found.clone());
        }
    }

    match state.is_empty() {
        true => Value::Null,
        false => Value::Object(state),
    }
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
                terminal_env: terminal_env(method.get("env")),
            })
        })
        .collect()
}

const ENV_MAX: usize = 32;
const ENV_VALUE_MAX: usize = 4096;

fn safe_env_name(name: &str) -> bool {
    let shaped = !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');

    /* loader variables run code first */
    shaped
        && !markhor_contract::env_names::is_reserved(name)
        && !name.starts_with("LD_")
        && !name.starts_with("DYLD_")
}

fn terminal_env(value: Option<&Value>) -> Result<Vec<(String, String)>, String> {
    let Some(object) = value.and_then(Value::as_object) else {
        return Ok(Vec::new());
    };
    let refused =
        || "the agent's sign-in command sets a variable Markhor does not allow".to_owned();

    if object.len() > ENV_MAX {
        return Err(refused());
    }

    object
        .iter()
        .map(|(name, value)| {
            let text = value
                .as_str()
                .filter(|text| text.len() <= ENV_VALUE_MAX && !text.contains('\0'));

            match (safe_env_name(name), text) {
                (true, Some(text)) => Ok((name.clone(), text.to_owned())),
                _ => Err(refused()),
            }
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

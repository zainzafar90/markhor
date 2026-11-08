/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts */
use markhor_contract::agent_mcp::{MCP_SERVER_NAME, ORIGIN_VAR, TurnSpawn};
use serde_json::{Map, Value, json};

/* wait_for_turn allows 1800 s */
const TOOL_TIMEOUT_SECS: u64 = 1_900;

/* token rides stdin config, never argv or env */
pub fn thread_config(spawn: &TurnSpawn) -> Option<Value> {
    let mut config = Map::new();

    if let Some(origin) = &spawn.origin {
        config.insert(
            format!("shell_environment_policy.set.{ORIGIN_VAR}"),
            json!(origin),
        );
    }

    if let Some(attach) = &spawn.mcp {
        config.insert(
            format!("mcp_servers.{MCP_SERVER_NAME}"),
            json!({
                "url": attach.url,
                "tool_timeout_sec": TOOL_TIMEOUT_SECS,
                "http_headers": { "Authorization": format!("Bearer {}", attach.token.reveal()) },
            }),
        );
    }

    (!config.is_empty()).then_some(Value::Object(config))
}

#[cfg(test)]
#[path = "thread-config-tests.rs"]
mod tests;

/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use std::fs::{DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_mcp::{MCP_SERVER_NAME, McpAttach};
use serde_json::json;

const CONFIG_FILE: &str = "mcp.json";
/* the wait tool blocks up to 30 minutes */
const TOOL_TIMEOUT_MS: u64 = 35 * 60 * 1000;

/* private per-turn token folder; removed with process */
pub struct McpConfigFile {
    dir: PathBuf,
}

impl McpConfigFile {
    pub fn write(attach: &McpAttach) -> Result<Self, AdapterError> {
        let dir = std::env::temp_dir().join(format!("markhor-claude-mcp-{}", uuid::Uuid::now_v7()));
        let failed = |error: std::io::Error| {
            AdapterError::Spawn(format!("could not write the agent tool config: {error}"))
        };

        DirBuilder::new().mode(0o700).create(&dir).map_err(failed)?;

        /* owned from here so failures still remove it */
        let file = Self { dir };
        let mut config = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(file.path())
            .map_err(failed)?;

        config
            .write_all(config_text(attach).as_bytes())
            .map_err(failed)?;

        Ok(file)
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(CONFIG_FILE)
    }
}

impl Drop for McpConfigFile {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.dir) {
            tracing::warn!(dir = %self.dir.display(), %error, "could not remove agent tool config folder");
        }
    }
}

fn config_text(attach: &McpAttach) -> String {
    json!({
        "mcpServers": {
            MCP_SERVER_NAME: {
                "type": "http",
                "url": attach.url,
                "headers": { "Authorization": format!("Bearer {}", attach.token.reveal()) },
                "timeout": TOOL_TIMEOUT_MS
            }
        }
    })
    .to_string()
}

/* token stays in the file; argv has path */
pub fn mcp_args(config: &Path, attach: &McpAttach) -> Vec<String> {
    let allowed: Vec<String> = attach
        .read_only_tools
        .iter()
        .map(|tool| format!("mcp__{MCP_SERVER_NAME}__{tool}"))
        .collect();
    let mut args = Vec::new();

    if !attach.own_mcp {
        /* else the CLI waits on the user's servers */
        args.push("--strict-mcp-config".to_owned());
    }

    args.push("--mcp-config".to_owned());
    args.push(config.display().to_string());

    if !allowed.is_empty() {
        args.push("--allowedTools".to_owned());
        args.push(allowed.join(","));
    }

    args
}

#[cfg(test)]
#[path = "mcp-config-tests.rs"]
mod tests;

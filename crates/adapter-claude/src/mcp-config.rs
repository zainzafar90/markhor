use std::fs::{DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde_json::json;
use zenro_contract::adapter::AdapterError;
use zenro_contract::agent_mcp::{MCP_SERVER_NAME, McpAttach};

const CONFIG_FILE: &str = "mcp.json";

/* private per-turn folder holding the token; removed with the process */
pub struct McpConfigFile {
    dir: PathBuf,
}

impl McpConfigFile {
    pub fn write(attach: &McpAttach) -> Result<Self, AdapterError> {
        let dir = std::env::temp_dir().join(format!("zenro-claude-mcp-{}", uuid::Uuid::now_v7()));
        let failed = |error: std::io::Error| {
            AdapterError::Spawn(format!("could not write the agent tool config: {error}"))
        };

        DirBuilder::new().mode(0o700).create(&dir).map_err(failed)?;

        /* owned from here, so a failed write still removes the folder */
        let file = Self { dir };
        let mut config = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(file.path())
            .map_err(failed)?;

        config
            .write_all(config_text(attach).as_bytes())
            .and_then(|()| config.sync_all())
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
                "headers": { "Authorization": format!("Bearer {}", attach.token.reveal()) }
            }
        }
    })
    .to_string()
}

/* the token stays in the file; argv carries only the path */
pub fn mcp_args(config: &Path, attach: &McpAttach) -> Vec<String> {
    let allowed: Vec<String> = attach
        .read_only_tools
        .iter()
        .map(|tool| format!("mcp__{MCP_SERVER_NAME}__{tool}"))
        .collect();
    let mut args = vec!["--mcp-config".to_owned(), config.display().to_string()];

    if !allowed.is_empty() {
        args.push("--allowedTools".to_owned());
        args.push(allowed.join(","));
    }

    args
}

#[cfg(test)]
#[path = "mcp-config-tests.rs"]
mod tests;

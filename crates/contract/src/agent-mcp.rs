use std::fmt;

use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::ids::{ConversationId, EnvironmentId, ProjectId};

/* children inherit it so previews find servers */
pub const ORIGIN_VAR: &str = "MARKHOR_ORIGIN";

pub const MCP_TOKEN_ENV: &str = "MARKHOR_MCP_TOKEN";

/* frozen: permission rules match mcp__markhor__<name> */
pub const MCP_SERVER_NAME: &str = "markhor";

/* never printed; Debug hides it */
#[derive(Clone, PartialEq, Eq)]
pub struct McpToken(String);

impl McpToken {
    pub fn new(secret: String) -> Self {
        Self(secret)
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for McpToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpToken(redacted)")
    }
}

/* one agent process's way back into Markhor */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAttach {
    pub url: String,
    pub token: McpToken,
    /* only these are pre-allowed; rest follow mode */
    pub read_only_tools: Vec<String>,
    /* false: the CLI loads only our server */
    pub own_mcp: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnSpawn {
    /* none: the variable is not set */
    pub origin: Option<String>,
    pub mcp: Option<McpAttach>,
    /* which configured ACP launch; other agents ignore it */
    pub acp_agent: Option<AcpAgentId>,
    /* none: the agent's own default folder */
    pub config_dir: Option<std::path::PathBuf>,
    /* project env from markhor.json */
    pub env: crate::project_env::ProjectEnv,
    /* Claude: compact first, then send the text */
    pub compact_first: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectAgentTools {
    pub enabled: bool,
    /* older clients omit it: off */
    #[serde(default)]
    pub show: bool,
    /* older clients omit it: off */
    #[serde(default)]
    pub own_mcp: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectAgentToolsReply {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub enabled: bool,
    /* older servers omit it: off */
    #[serde(default)]
    pub show: bool,
    /* older servers omit it: off */
    #[serde(default)]
    pub own_mcp: bool,
}

/* device id, or host */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectAgentToolsChanged {
    pub project_id: ProjectId,
    pub enabled: bool,
    /* old journal rows lack it: off */
    #[serde(default)]
    pub show: bool,
    /* old journal rows lack it: off */
    #[serde(default)]
    pub own_mcp: bool,
    pub device: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpOutcome {
    Ok,
    /* a rule said no */
    Refused,
    Failed,
}

/* never holds arguments or text */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpToolCall {
    pub tool: String,
    pub outcome: McpOutcome,
    pub reason: Option<String>,
    /* the child chat the call acted on */
    pub target: Option<ConversationId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_never_shows_in_debug_output() {
        let attach = McpAttach {
            url: "http://127.0.0.1:1/mcp".to_owned(),
            token: McpToken::new("zmcp_secret".to_owned()),
            read_only_tools: Vec::new(),
            own_mcp: false,
        };

        assert!(!format!("{attach:?}").contains("zmcp_secret"));
    }

    #[test]
    fn a_default_spawn_adds_nothing() {
        let spawn = TurnSpawn::default();

        assert_eq!(spawn.origin, None);
        assert_eq!(spawn.mcp, None);
    }
}

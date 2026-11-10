use serde::{Deserialize, Serialize};

use crate::agent_controls::{PermissionMode, PlanMode};
use crate::agent_options::AgentOptions;
use crate::ids::{ConversationId, EnvironmentId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subagents {
    On,
    Off,
}

impl Subagents {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
        }
    }
}

/* null fields stay unchanged; all null is invalid */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatSettings {
    #[serde(default)]
    pub subagents: Option<Subagents>,
    #[serde(default)]
    pub default_model: Option<String>,
    #[serde(default)]
    pub permission_mode: Option<PermissionMode>,
    #[serde(default)]
    pub plan: Option<PlanMode>,
    /* "default": the agent's own default */
    #[serde(default)]
    pub effort: Option<String>,
    /* a change from an older revision conflicts */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_settings_revision: Option<u64>,
}

/* uncached_reread: the next turn misses the cache once */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatSettingsReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub conversation_id: ConversationId,
    pub subagents: Subagents,
    pub default_model: String,
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    pub effort: String,
    #[serde(default, skip_serializing_if = "AgentOptions::is_default")]
    pub agent_options: AgentOptions,
    pub settings_revision: u64,
    pub uncached_reread: bool,
}

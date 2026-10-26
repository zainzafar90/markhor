use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::chat_settings::Subagents;
use crate::harness::Harness;
use crate::ids::{AccountId, ProjectId};

/* data of conversation.created */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatedFacts {
    pub title: String,
    pub default_model: String,
    pub cwd: String,
    pub harness: Harness,
    /* absent in events journaled before v8 */
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    pub subagents: Subagents,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    /* a fork keeps its source turn's account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<AccountId>,
}

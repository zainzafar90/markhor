use serde::{Deserialize, Serialize};

use crate::agent_controls::{PermissionMode, PlanMode};
use crate::agent_options::AgentOptions;
use crate::block::{AttentionKind, ConversationStatus};
use crate::handoff::PendingSwitch;
use crate::harness::Harness;
use crate::ids::EnvironmentId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationSummary {
    pub conversation_id: crate::ids::ConversationId,
    pub title: String,
    pub status: ConversationStatus,
    pub last_activity_at: String,
    pub queue_paused_reason: Option<String>,
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<crate::acp_agent::AcpAgentId>,
    /* none: the Default account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<crate::ids::AccountId>,
    /* "default": the agent's own default */
    pub default_model: String,
    /* seq of the last settings change; 0: never */
    pub settings_revision: u64,
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    /* "default": the agent's own default */
    pub effort: String,
    #[serde(default, skip_serializing_if = "AgentOptions::is_default")]
    pub agent_options: AgentOptions,
    pub attention: Option<AttentionKind>,
    pub project_id: Option<crate::ids::ProjectId>,
    pub worktree_id: Option<crate::ids::WorktreeId>,
    pub archived: bool,
    /* last finished or needs-you seq; 0: none */
    pub output_seq: u64,
    pub marks: crate::conversation_marks::ConversationMarks,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_switch: Option<PendingSwitch>,
    /* absent: a person started it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_by: Option<crate::ids::ConversationId>,
    /* set while moving, moved away, or arrived */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_move: Option<crate::transfer_link::ChatMove>,
    /* absent: no run has ended */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run_outcome: Option<crate::conversation_outcome::LastRunOutcome>,
    /* set while attention is an approval or question */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_ask: Option<crate::conversation_outcome::PendingAsk>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub background_tasks: Vec<crate::background_task::BackgroundTask>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub background_task_count: u32,
    /* epoch ms the agent's own wake-up is due */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wakeup_at: Option<u64>,
    /* the last run's end; absent: never ran */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_model_at: Option<String>,
    /* context size then; absent: unknown */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
    /* a live worktree has a pull request */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_pr: bool,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationList {
    pub environment_id: EnvironmentId,
    pub conversations: Vec<ConversationSummary>,
}

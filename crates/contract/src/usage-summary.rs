use serde::{Deserialize, Serialize};

use crate::context_window::ContextFill;
use crate::harness::Harness;
use crate::ids::{ConversationId, EnvironmentId};
use crate::mcp_server_state::McpServerState;
use crate::usage::TokenCounts;

/* rolling windows ending now: 1, 7, 30 days */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SummaryRange {
    Day,
    Week,
    Month,
}

impl SummaryRange {
    pub fn days(self) -> u32 {
        match self {
            Self::Day => 1,
            Self::Week => 7,
            Self::Month => 30,
        }
    }
}

/* counts: known runs only; null when none */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelUsageSummary {
    pub model: String,
    pub runs: u64,
    pub unknown_runs: u64,
    /* counted runs missing sub-agent tokens */
    pub partial_runs: u64,
    pub counts: Option<TokenCounts>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentUsageSummary {
    pub harness: Harness,
    pub runs: u64,
    pub unknown_runs: u64,
    pub partial_runs: u64,
    pub counts: Option<TokenCounts>,
    pub models: Vec<ModelUsageSummary>,
}

/* sums run deltas, never session totals */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageSummaryReply {
    pub environment_id: EnvironmentId,
    pub range: SummaryRange,
    pub since: String,
    pub agents: Vec<AgentUsageSummary>,
}

/* one chat's runs, summed like the summary */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatUsageReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub runs: u64,
    pub unknown_runs: u64,
    pub partial_runs: u64,
    pub counts: Option<TokenCounts>,
    /* the latest reading; null: unknown */
    pub context: Option<ContextFill>,
    /* newest state per server; empty: none reported */
    #[serde(default)]
    pub mcp_servers: Vec<McpServerState>,
}

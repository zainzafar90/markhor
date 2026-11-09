/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubagentStatus {
    Running,
    Completed,
    Failed,
    Stopped,
}

/* one sub-agent's live state, newest per task wins */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubagentUpdate {
    /* the parent's Agent call that started it */
    pub tool_id: String,
    pub task_id: String,
    pub status: SubagentStatus,
    pub description: String,
    /* its final words, once it ends */
    pub summary: Option<String>,
    pub last_tool: Option<String>,
    pub tool_uses: u32,
    pub total_tokens: u64,
}

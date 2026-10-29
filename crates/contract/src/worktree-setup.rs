use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, ScriptRunId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStage {
    CopyFiles,
    Script,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
    Skipped,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupStep {
    pub stage: SetupStage,
    pub status: StageStatus,
    pub detail: Option<String>,
}

/* run_id identifies the latest setup for cancellation */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeSetup {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub steps: Vec<SetupStep>,
    pub run_id: Option<ScriptRunId>,
}

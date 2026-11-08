use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::EnvironmentId;

/* cache: the probe failed, last good list */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSource {
    Agent,
    Static,
    Cache,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub label: String,
    pub is_default: bool,
    /* null: the agent does not say */
    pub efforts: Option<Vec<String>>,
    /* tokens; null: the agent does not say */
    #[serde(default)]
    pub context_window: Option<u64>,
    /* null: the agent does not say */
    #[serde(default)]
    pub accepts_images: Option<bool>,
}

/* what an adapter's own probe found */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbedModels {
    pub source: ModelSource,
    pub models: Vec<ModelInfo>,
}

/* models null: unknown, never an empty guess */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentModels {
    pub harness: Harness,
    pub source: Option<ModelSource>,
    pub fetched_at: Option<String>,
    pub models: Option<Vec<ModelInfo>>,
    /* why the list is cached or unknown */
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelsReply {
    pub environment_id: EnvironmentId,
    pub agents: Vec<AgentModels>,
}

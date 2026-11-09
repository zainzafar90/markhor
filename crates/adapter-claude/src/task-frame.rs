use serde::Deserialize;

use crate::null_default::null_default;

/* task_started, task_progress and task_notification fields */
#[derive(Debug, Default, Deserialize)]
pub struct TaskFields {
    #[serde(default, deserialize_with = "null_default")]
    pub task_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub tool_use_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub task_type: String,
    #[serde(default, deserialize_with = "null_default")]
    pub description: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default, deserialize_with = "null_default")]
    pub status: String,
    #[serde(default)]
    pub last_tool_name: Option<String>,
    #[serde(default, deserialize_with = "null_default")]
    pub usage: TaskUsage,
}

#[derive(Debug, Default, Deserialize)]
pub struct TaskUsage {
    #[serde(default, deserialize_with = "null_default")]
    pub total_tokens: u64,
    #[serde(default, deserialize_with = "null_default")]
    pub tool_uses: u32,
}

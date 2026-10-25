use serde::{Deserialize, Serialize};

use crate::context_window::COMPACT_COMMAND;
use crate::harness::Harness;
use crate::ids::EnvironmentId;

/* skills may appear mid-message; commands only first */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentCommandKind {
    Command,
    Skill,
}

/* name without the leading slash */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCommand {
    pub name: String,
    pub description: Option<String>,
    pub kind: AgentCommandKind,
}

/* commands null: unknown, never an empty guess */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCommandsReply {
    pub environment_id: EnvironmentId,
    pub harness: Harness,
    pub commands: Option<Vec<AgentCommand>>,
    pub fetched_at: Option<String>,
    /* why the list is old or unknown */
    pub problem: Option<String>,
}

/* every adapter routes it to native compaction */
pub fn compact_command() -> AgentCommand {
    AgentCommand {
        name: COMPACT_COMMAND.trim_start_matches('/').to_owned(),
        description: Some("Summarise the chat to free context".to_owned()),
        kind: AgentCommandKind::Command,
    }
}

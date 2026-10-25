use serde::{Deserialize, Serialize};

use crate::event::Event;
use crate::ids::{CommandId, ConversationId, EnvironmentId, JournalGeneration, RunId, Seq};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub seq: Seq,
    /* null for project.* and usage.limits_observed */
    pub conversation_id: Option<ConversationId>,
    pub run_id: Option<RunId>,
    pub command_id: Option<CommandId>,
    pub at: String,
    #[serde(flatten)]
    pub event: Event,
}

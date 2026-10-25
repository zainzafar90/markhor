use serde::{Deserialize, Serialize};

use crate::ids::{CommandId, EnvironmentId, RunId};

/* only a queued command can change */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditCommand {
    pub text: String,
}

/* Send now: the queued row becomes a steer */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteerQueued {
    pub expected_run_id: RunId,
    #[serde(default)]
    pub expected_environment_id: Option<EnvironmentId>,
    /* the row's text, or its edit box's */
    pub text: String,
}

/* before null: to the back of the queue */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveCommand {
    pub before: Option<CommandId>,
}

/* new places; old ones swap among themselves */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueMove {
    pub command_id: CommandId,
    pub queue_position: u64,
    pub ordinal: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolveAction {
    Cancel,
    MarkDone,
}

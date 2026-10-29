use serde::{Deserialize, Serialize};
use zenro_contract::command::SubmitCommand;

/* Deliver is retried by the worker; Held waits for the user */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Deliver,
    Held,
}

/* a send the server has not acknowledged, kept under its command id */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredSend {
    pub origin: String,
    pub conversation_id: String,
    pub command: SubmitCommand,
    #[serde(default)]
    pub phase: Phase,
    #[serde(default)]
    pub attempt: u64,
    #[serde(skip)]
    pub in_flight: bool,
}

impl StoredSend {
    pub fn new(origin: String, conversation_id: String, command: SubmitCommand) -> Self {
        Self {
            origin,
            conversation_id,
            command,
            phase: Phase::Deliver,
            attempt: 0,
            in_flight: false,
        }
    }

    pub fn id(&self) -> String {
        self.command.command_id.to_string()
    }
}

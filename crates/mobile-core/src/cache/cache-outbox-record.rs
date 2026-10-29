use serde::{Deserialize, Serialize};
use zenro_contract::command::SubmitCommand;

/* a send saved before its first POST, retried with the same command id */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredSend {
    pub origin: String,
    pub conversation_id: String,
    pub command: SubmitCommand,
}

impl StoredSend {
    pub fn new(origin: String, conversation_id: String, command: SubmitCommand) -> Self {
        Self {
            origin,
            conversation_id,
            command,
        }
    }
}

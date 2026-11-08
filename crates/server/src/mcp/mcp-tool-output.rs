use markhor_contract::ids::ConversationId;
use serde_json::Value;

pub struct ToolOutput {
    pub value: Value,
    /* child chat the call acted on, for journal */
    pub target: Option<ConversationId>,
    /* journal row already committed with the mutation */
    pub journaled: bool,
}

impl ToolOutput {
    pub fn plain(value: Value) -> Self {
        Self {
            value,
            target: None,
            journaled: false,
        }
    }

    pub fn on(value: Value, target: ConversationId) -> Self {
        Self {
            value,
            target: Some(target),
            journaled: false,
        }
    }

    pub fn journaled(self) -> Self {
        Self {
            journaled: true,
            ..self
        }
    }
}

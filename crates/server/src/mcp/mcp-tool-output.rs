use markhor_contract::ids::ConversationId;
use serde_json::Value;

pub struct ToolOutput {
    pub value: Value,
    /* the child chat the call acted on, for the journal */
    pub target: Option<ConversationId>,
}

impl ToolOutput {
    pub fn plain(value: Value) -> Self {
        Self {
            value,
            target: None,
        }
    }

    pub fn on(value: Value, target: ConversationId) -> Self {
        Self {
            value,
            target: Some(target),
        }
    }
}

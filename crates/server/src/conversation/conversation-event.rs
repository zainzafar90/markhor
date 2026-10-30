use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;

use crate::journal::append::NewEvent;

pub fn chat_event(conversation_id: ConversationId, event: Event) -> NewEvent {
    NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event,
    }
}

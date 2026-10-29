use std::collections::HashMap;

use zenro_contract::block::{BlockPage, ConversationSummary};
use zenro_contract::ids::{ConversationId, EnvironmentId};
use zenro_contract::project::Project;
use zenro_contract::todo_list::TodoItem;
use zenro_contract::turn_diff::TurnSummary;
use zenro_contract::usage_limits::LimitsReply;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AskKind;

/* the demo server's whole world */
pub struct DemoState {
    pub environment_id: EnvironmentId,
    pub journal_generation: u64,
    pub seq: u64,
    pub chats: Vec<ConversationSummary>,
    pub pages: HashMap<ConversationId, BlockPage>,
    pub todos: HashMap<ConversationId, Vec<TodoItem>>,
    pub turns: HashMap<ConversationId, Vec<TurnSummary>>,
    pub projects: Vec<Project>,
    pub limits: LimitsReply,
}

impl DemoState {
    pub fn chat_mut(&mut self, id: ConversationId) -> Result<&mut ConversationSummary, CoreError> {
        self.chats
            .iter_mut()
            .find(|chat| chat.conversation_id == id)
            .ok_or_else(|| CoreError::internal("demo chat is missing"))
    }

    /* the chat whose pending ask has this id */
    pub fn chat_asking(&self, ask: AskKind, id: &str) -> Option<ConversationId> {
        use zenro_contract::conversation_outcome::PendingAsk;

        self.chats
            .iter()
            .find_map(|chat| match (&chat.pending_ask, ask) {
                (Some(PendingAsk::Approval { approval_id, .. }), AskKind::Approval)
                    if approval_id.to_string() == id =>
                {
                    Some(chat.conversation_id)
                }
                (Some(PendingAsk::Question { question_id, .. }), AskKind::Question)
                    if question_id.to_string() == id =>
                {
                    Some(chat.conversation_id)
                }
                _ => None,
            })
    }
}

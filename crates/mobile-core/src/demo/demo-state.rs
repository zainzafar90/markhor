use std::collections::HashMap;

use markhor_contract::block::{BlockPage, ConversationSummary};
use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::project::Project;
use markhor_contract::todo_list::TodoItem;
use markhor_contract::turn_diff::TurnSummary;
use markhor_contract::usage_limits::LimitsReply;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AskKind;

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

    pub fn chat_asking(&self, ask: AskKind, id: &str) -> Option<ConversationId> {
        use markhor_contract::conversation_outcome::PendingAsk;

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

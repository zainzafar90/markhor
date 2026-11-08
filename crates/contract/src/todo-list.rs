use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoItem {
    /* task tools only; snapshots key by position */
    pub id: Option<String>,
    pub text: String,
    pub status: TodoStatus,
}

/* the agent's whole current list; empty clears it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoSnapshot {
    pub items: Vec<TodoItem>,
    /* codex update_plan note; absent: none */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoListReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    /* seq of its run.todos source; 0: none */
    pub seq: u64,
    pub items: Vec<TodoItem>,
    /* the note sent with that list; null: none */
    #[serde(default)]
    pub explanation: Option<String>,
}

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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoListReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    /* seq of the run.todos it came from; 0: none */
    pub seq: u64,
    pub items: Vec<TodoItem>,
}

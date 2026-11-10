use markhor_contract::ids::{CommandId, ConversationId, RunId, ScheduleTaskId};
use uuid::Uuid;

use crate::command::derived_id::uuid_from_digest;

/* same key, same id: retries replay */
fn derive(purpose: &str, parent: ConversationId, parts: &[&str]) -> Uuid {
    let lengths: Vec<[u8; 8]> = parts
        .iter()
        .map(|part| (part.len() as u64).to_be_bytes())
        .collect();
    let mut framed: Vec<&[u8]> = vec![purpose.as_bytes(), parent.0.as_bytes()];

    for (length, part) in lengths.iter().zip(parts) {
        framed.push(length);
        framed.push(part.as_bytes());
    }

    uuid_from_digest(b"markhor.mcp.v1", &framed)
}

pub fn child_chat_id(parent: ConversationId, key: &str) -> ConversationId {
    ConversationId(derive("chat", parent, &[key]))
}

pub fn first_message_id(parent: ConversationId, key: &str) -> CommandId {
    CommandId(derive("first-message", parent, &[key]))
}

pub fn message_id(parent: ConversationId, child: ConversationId, key: &str) -> CommandId {
    CommandId(derive("message", parent, &[&child.to_string(), key]))
}

pub fn task_id(parent: ConversationId, key: &str) -> ScheduleTaskId {
    ScheduleTaskId(derive("task", parent, &[key]))
}

/* request id is the retry-stable value */
pub fn run_now_operation(
    parent: ConversationId,
    run: RunId,
    session: u64,
    request_id: &str,
    key: &str,
) -> Uuid {
    derive(
        "run-now",
        parent,
        &[&run.to_string(), &session.to_string(), request_id, key],
    )
}

#[cfg(test)]
#[path = "mcp-ids-tests.rs"]
mod tests;

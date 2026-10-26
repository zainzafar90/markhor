use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};
use zenro_contract::ids::{CommandId, ConversationId, ScheduleTaskId};

/* same caller, same key: same id, so a retry replays */
fn derive(purpose: &str, parent: ConversationId, parts: &[&str]) -> Uuid {
    let mut hasher = Sha256::new();

    hasher.update(b"zenro.mcp.v1");
    hasher.update(purpose.as_bytes());
    hasher.update(parent.0.as_bytes());

    for part in parts {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part.as_bytes());
    }

    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];

    for (slot, byte) in bytes.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }

    Builder::from_custom_bytes(bytes).into_uuid()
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

#[cfg(test)]
#[path = "mcp-ids-tests.rs"]
mod tests;

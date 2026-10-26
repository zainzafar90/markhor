use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};
use zenro_contract::ids::{CommandId, ConversationId, ScheduleTaskId};

/* one task and due time always give the same ids */
fn derive(purpose: &str, task_id: ScheduleTaskId, due_at: i64) -> Uuid {
    let mut hasher = Sha256::new();

    hasher.update(b"zenro.schedule.v1");
    hasher.update(purpose.as_bytes());
    hasher.update(task_id.0.as_bytes());
    hasher.update(due_at.to_be_bytes());

    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];

    for (slot, byte) in bytes.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }

    Builder::from_custom_bytes(bytes).into_uuid()
}

pub fn run_command_id(task_id: ScheduleTaskId, due_at: i64) -> CommandId {
    CommandId(derive("command", task_id, due_at))
}

pub fn run_conversation_id(task_id: ScheduleTaskId, due_at: i64) -> ConversationId {
    ConversationId(derive("conversation", task_id, due_at))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(byte: u8) -> ScheduleTaskId {
        ScheduleTaskId(Uuid::from_bytes([byte; 16]))
    }

    #[test]
    fn the_same_task_and_due_time_always_give_the_same_command_id() {
        assert_eq!(
            run_command_id(task(1), 1_000),
            run_command_id(task(1), 1_000)
        );
    }

    #[test]
    fn another_task_or_due_time_gives_another_id() {
        let base = run_command_id(task(1), 1_000);

        assert_ne!(base, run_command_id(task(2), 1_000));
        assert_ne!(base, run_command_id(task(1), 1_001));
    }

    #[test]
    fn a_command_and_its_chat_never_share_an_id() {
        let command = run_command_id(task(1), 1_000);
        let chat = run_conversation_id(task(1), 1_000);

        assert_ne!(command.0, chat.0);
    }
}

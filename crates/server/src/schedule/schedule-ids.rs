use markhor_contract::ids::{CommandId, ConversationId, ScheduleTaskId};
use uuid::Uuid;

use crate::command::derived_id::uuid_from_digest;

/* same task and due time, same ids */
fn derive(purpose: &str, task_id: ScheduleTaskId, due_at: i64) -> Uuid {
    uuid_from_digest(
        b"markhor.schedule.v1",
        &[
            purpose.as_bytes(),
            task_id.0.as_bytes(),
            &due_at.to_be_bytes(),
        ],
    )
}

/* click has no timer second; operation names it */
fn derive_click(purpose: &str, task_id: ScheduleTaskId, operation: Uuid) -> Uuid {
    uuid_from_digest(
        b"markhor.schedule.click.v1",
        &[
            purpose.as_bytes(),
            task_id.0.as_bytes(),
            operation.as_bytes(),
        ],
    )
}

pub fn click_command_id(task_id: ScheduleTaskId, operation: Uuid) -> CommandId {
    CommandId(derive_click("command", task_id, operation))
}

pub fn click_conversation_id(task_id: ScheduleTaskId, operation: Uuid) -> ConversationId {
    ConversationId(derive_click("conversation", task_id, operation))
}

pub fn run_command_id(task_id: ScheduleTaskId, due_at: i64) -> CommandId {
    CommandId(derive("command", task_id, due_at))
}

pub fn run_conversation_id(task_id: ScheduleTaskId, due_at: i64) -> ConversationId {
    ConversationId(derive("conversation", task_id, due_at))
}

/* one auto-resume per failed turn */
pub fn auto_resume_task_id(chat: ConversationId, end_seq: i64) -> ScheduleTaskId {
    ScheduleTaskId(uuid_from_digest(
        b"markhor.schedule.auto-resume.v1",
        &[chat.0.as_bytes(), &end_seq.to_be_bytes()],
    ))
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

    #[test]
    fn derived_ids_are_stable() {
        assert_eq!(
            run_command_id(task(1), 1_000).0.to_string(),
            "cf3b3bf9-f67d-82cf-b2cc-348fb2b2dba6"
        );
        assert_eq!(
            run_conversation_id(task(1), 1_000).0.to_string(),
            "f43ac20d-dba9-8a60-bf7f-8c055d6d5108"
        );
    }
}

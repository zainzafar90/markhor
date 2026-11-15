use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::CommandId;

/* no attachments, no run or environment guard */
pub fn text_command(command_id: CommandId, kind: CommandKind, text: String) -> SubmitCommand {
    SubmitCommand {
        command_id,
        kind,
        text,
        settings: CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: None,
        attachments: Vec::new(),
        images_as_files: false,
        skip_idle_compaction: false,
        retry_of: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_command_carries_only_its_id_kind_and_text() {
        let id = CommandId(uuid::Uuid::nil());
        let command = text_command(id, CommandKind::QueueNext, "hi".to_owned());

        assert_eq!(command.text, "hi");
        assert_eq!(command.kind, CommandKind::QueueNext);
        assert!(command.attachments.is_empty());
        assert!(!command.images_as_files);
        assert!(command.expected_run_id.is_none());
        assert!(command.expected_environment_id.is_none());
    }
}

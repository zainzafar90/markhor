use markhor_contract::ids::{AttachmentId, CommandId, ConversationId, TransferId};

use crate::command::derived_id::uuid_from_digest;

const DOMAIN: &[u8] = b"markhor.transfer.v1";

/* minted from the new chat, so a move back never clashes */
pub fn moved_block_id(chat: ConversationId, position: u64) -> String {
    format!("mv:{chat}:{position}")
}

fn derived(kind: &[u8], transfer: TransferId, source: &[u8]) -> uuid::Uuid {
    uuid_from_digest(DOMAIN, &[kind, transfer.0.as_bytes(), source])
}

pub fn moved_attachment_id(transfer: TransferId, source: AttachmentId) -> AttachmentId {
    AttachmentId(derived(b"attachment", transfer, source.0.as_bytes()))
}

/* the command a moved attachment or queued message belongs to */
pub fn moved_command_id(transfer: TransferId, source_command: &str) -> CommandId {
    CommandId(derived(b"command", transfer, source_command.as_bytes()))
}

/* the chat a transfer creates on its target; the same id on every resend */
pub fn target_chat_id(transfer: TransferId) -> ConversationId {
    ConversationId(derived(b"chat", transfer, b""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resend_gets_the_same_ids_and_a_second_move_gets_new_ones() {
        let first = TransferId::new_v7();
        let second = TransferId::new_v7();
        let attachment = AttachmentId::new_v7();

        assert_eq!(target_chat_id(first), target_chat_id(first));
        assert_ne!(target_chat_id(first), target_chat_id(second));
        assert_eq!(
            moved_attachment_id(first, attachment),
            moved_attachment_id(first, attachment)
        );
        assert_ne!(
            moved_attachment_id(first, attachment),
            moved_attachment_id(second, attachment)
        );
        assert_ne!(
            moved_attachment_id(first, attachment).0,
            attachment.0,
            "a move back must not reuse the source id"
        );
    }
}

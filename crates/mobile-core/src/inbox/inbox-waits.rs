use std::collections::HashMap;

use markhor_contract::block::ConversationSummary;

use crate::ffi::ffi_records_inbox::CardStatus;
use crate::inbox::inbox_card::status_of;

pub fn observe_waits(chats: &[ConversationSummary], waits: &mut HashMap<String, i64>, now: i64) {
    for chat in chats {
        let id = chat.conversation_id.to_string();

        if status_of(chat) == CardStatus::NeedsYou {
            waits.entry(id).or_insert(now);
        } else {
            waits.remove(&id);
        }
    }
}

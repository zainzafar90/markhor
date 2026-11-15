use markhor_contract::block::ConversationSummary;

use crate::ffi::ffi_records_shared_settings::ShelfServerSetting;
use crate::ffi::ffi_records_shelf::ShelfRule;

/* what to do with a choice saved on this device */
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ShelfMigration {
    Nothing,
    /* the server's value wins; copy it down */
    AdoptServer,
    /* the server has none: send this device's */
    PushLocal,
}

/* a default is not a choice, so it never overwrites the server */
#[uniffi::export]
pub fn shelf_migration(server: ShelfServerSetting, local: ShelfRule) -> ShelfMigration {
    if server.configured {
        return match server.rule == local {
            true => ShelfMigration::Nothing,
            false => ShelfMigration::AdoptServer,
        };
    }

    match local == ShelfRule::default() {
        true => ShelfMigration::Nothing,
        false => ShelfMigration::PushLocal,
    }
}

/* the chats among `local` that this server knows */
pub fn known_chats<'a>(
    local: &[String],
    chats: &'a [ConversationSummary],
) -> Vec<&'a ConversationSummary> {
    chats
        .iter()
        .filter(|chat| local.contains(&chat.conversation_id.to_string()))
        .collect()
}

/* known chats the server has not marked yet */
pub fn kept_to_mark(local: &[String], chats: &[ConversationSummary]) -> Vec<String> {
    known_chats(local, chats)
        .into_iter()
        .filter(|chat| !chat.marks.keep_on_deck)
        .map(|chat| chat.conversation_id.to_string())
        .collect()
}

#[cfg(test)]
#[path = "inbox-shelf-migrate-tests.rs"]
mod tests;

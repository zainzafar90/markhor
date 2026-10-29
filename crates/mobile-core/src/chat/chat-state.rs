use crate::chat::chat_demo::Rows;
use crate::chat::chat_rows::RowStore;
use crate::ffi::ffi_records_composer::SendMode;
use crate::ffi::ffi_records_settings::ChatSettingsView;

pub struct Queued {
    pub command_id: String,
    pub text: String,
    pub attachments: Vec<String>,
}

pub struct ChatState {
    pub rows: RowStore,
    pub older: Vec<Rows>,
    pub running: bool,
    pub run_id: Option<String>,
    pub stopping: bool,
    pub turn_text: String,
    pub context: Option<u8>,
    pub queued: Vec<Queued>,
    pub failed: Vec<Queued>,
    pub settings: ChatSettingsView,
    pub preferred: SendMode,
}

impl ChatState {
    pub fn has_older(&self) -> bool {
        !self.older.is_empty()
    }

    pub fn queued_at(&self, command_id: &str) -> Option<usize> {
        self.queued
            .iter()
            .position(|queued| queued.command_id == command_id)
    }
}

use std::collections::{HashMap, HashSet};

use zenro_contract::command::SubmitCommand;
use zenro_contract::event::EventEnvelope;

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_demo::Rows;
use crate::chat::chat_rows::RowStore;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendMode;
use crate::ffi::ffi_records_settings::ChatSettingsView;
use crate::rich::rich_stream::RichStream;

pub struct Queued {
    pub command_id: String,
    pub text: String,
    pub attachments: Vec<String>,
}

/* a send the server has not confirmed yet */
pub struct Pending {
    pub command: SubmitCommand,
    pub state: SendState,
}

#[derive(Default)]
pub struct Live {
    pub blocks: BlockIndex,
    pub streams: HashMap<String, RichStream>,
    pub row_of: HashMap<String, String>,
    pub seq: u64,
    pub generation: Option<u64>,
    pub next_before: Option<u64>,
    pub loaded: bool,
    pub loading: bool,
    pub buffer: Vec<EventEnvelope>,
    /* events were dropped while the page loaded; that page is stale */
    pub overflowed: bool,
    pub pending: Vec<Pending>,
    /* commands cancelled while the server could not say if they ran */
    pub uncertain: HashSet<String>,
    pub streaming: Option<String>,
    pub failure: Option<String>,
}

pub struct ChatState {
    pub rows: RowStore,
    pub older: Vec<Rows>,
    pub running: bool,
    pub run_id: Option<String>,
    pub stopping: bool,
    /* None: the active turn's prompt is not known yet */
    pub turn_text: Option<String>,
    pub context: Option<u8>,
    pub queued: Vec<Queued>,
    pub failed: Vec<Queued>,
    pub settings: ChatSettingsView,
    pub preferred: SendMode,
    pub live: Live,
}

impl ChatState {
    pub fn has_older(&self) -> bool {
        !self.older.is_empty() || self.live.next_before.is_some()
    }

    pub fn queued_at(&self, command_id: &str) -> Option<usize> {
        self.queued
            .iter()
            .position(|queued| queued.command_id == command_id)
    }
}

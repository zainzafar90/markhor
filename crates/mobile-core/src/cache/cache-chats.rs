use std::sync::{Mutex, PoisonError};

use markhor_contract::block::Block;
use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, remove, write_json};
use crate::ffi::ffi_error::CoreError;

const FILE: &str = "chat-blocks.json";
pub const MAX_CHATS: usize = 30;
pub const MAX_BLOCKS: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatEntry {
    pub conversation_id: String,
    pub journal_generation: u64,
    pub seq: u64,
    pub next_before: Option<u64>,
    pub blocks: Vec<Block>,
}

#[derive(Default, Serialize, Deserialize)]
struct Book {
    origin: String,
    /* most recent first */
    entries: Vec<ChatEntry>,
}

#[derive(Default)]
struct State {
    epoch: u64,
    book: Option<Book>,
}

/* the last 100 blocks of the 30 most recent chats; fenced by epoch */
pub struct ChatCache {
    dir: String,
    state: Mutex<State>,
}

impl ChatCache {
    pub fn new(dir: String) -> Self {
        Self {
            dir,
            state: Mutex::default(),
        }
    }

    pub fn begin(&self, epoch: u64) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        state.epoch = epoch;
        state.book = None;
    }

    fn book<'a>(&self, state: &'a mut State, origin: &str) -> Result<&'a mut Book, CoreError> {
        /* a book loaded for another server is never reused */
        if state
            .book
            .as_ref()
            .is_some_and(|book| book.origin != origin)
        {
            state.book = None;
        }

        if state.book.is_none() {
            let found = if self.dir.is_empty() {
                None
            } else {
                read_json::<Book>(&self.dir, FILE)?
            };

            state.book = Some(
                found
                    .filter(|book| book.origin == origin)
                    .unwrap_or_else(|| Book {
                        origin: origin.to_owned(),
                        entries: Vec::new(),
                    }),
            );
        }

        Ok(state.book.get_or_insert_with(Book::default))
    }

    pub fn load(&self, origin: &str, chat: &str) -> Result<Option<ChatEntry>, CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let book = self.book(&mut state, origin)?;

        Ok(book
            .entries
            .iter()
            .find(|entry| entry.conversation_id == chat)
            .cloned())
    }

    /* false: the pairing changed, nothing written */
    pub fn save(&self, epoch: u64, origin: &str, mut entry: ChatEntry) -> Result<bool, CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        if state.epoch != epoch {
            return Ok(false);
        }

        let excess = entry.blocks.len().saturating_sub(MAX_BLOCKS);

        entry.blocks.drain(..excess);

        let book = self.book(&mut state, origin)?;

        book.entries
            .retain(|each| each.conversation_id != entry.conversation_id);
        book.entries.insert(0, entry);
        book.entries.truncate(MAX_CHATS);

        if self.dir.is_empty() {
            return Ok(true);
        }

        write_json(&self.dir, FILE, &*book)?;

        Ok(true)
    }

    pub fn clear(&self, epoch: u64) -> Result<(), CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        state.epoch = epoch;
        state.book = None;

        if self.dir.is_empty() {
            return Ok(());
        }

        remove(&self.dir, FILE)
    }
}

#[cfg(test)]
#[path = "cache-chats-tests.rs"]
mod tests;

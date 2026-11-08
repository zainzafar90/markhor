use std::collections::HashMap;

use markhor_contract::ids::{CommandId, ConversationId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModelOutcome {
    Refused,
    Unconfirmed,
}

/* a retry keeps both ids, so nothing repeats */
#[derive(Default)]
pub struct Memo {
    held: Option<(String, ConversationId, CommandId)>,
    base_note: Option<(String, String)>,
    model_notes: HashMap<String, ModelOutcome>,
}

impl Memo {
    pub fn ids_for(&mut self, key: &str) -> (ConversationId, CommandId) {
        if let Some((held, chat, command)) = &self.held
            && held == key
        {
            return (*chat, *command);
        }

        let ids = (ConversationId::new_v7(), CommandId::new_v7());

        self.held = Some((key.to_owned(), ids.0, ids.1));

        ids
    }

    pub fn forget(&mut self) {
        self.held = None;
    }

    pub fn note_base(&mut self, chat: &str, reason: String) {
        self.base_note = Some((chat.to_owned(), reason));
    }

    pub fn take_base_note(&mut self, chat: &str) -> Option<String> {
        self.base_note
            .take_if(|(noted, _)| noted == chat)
            .map(|(_, reason)| reason)
    }

    pub fn note_model(&mut self, chat: &str, outcome: ModelOutcome) {
        self.model_notes.insert(chat.to_owned(), outcome);
    }

    pub fn take_model_note(&mut self, chat: &str) -> Option<ModelOutcome> {
        self.model_notes.remove(chat)
    }
}

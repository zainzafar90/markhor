use std::collections::HashMap;

use zenro_contract::block::ConversationSummary;
use zenro_contract::usage_limits::AgentLimits;

use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::InboxSnapshot;
use crate::inbox::inbox_card::CardFacts;
use crate::inbox::inbox_snapshot::split_cards;
use crate::pair::pair_record::Pairing;

/* everything the session knows; one lock, short holds */
pub struct State {
    pub connection: ConnectionState,
    pub pairing: Option<Pairing>,
    pub chats: Vec<ConversationSummary>,
    pub facts: CardFacts,
    /* output_seq the saved diff totals were read at */
    pub changes_at: HashMap<String, u64>,
    pub agents: Vec<AgentLimits>,
    /* approvals shown whole on this connection and allowed to be allowed */
    pub confirmed: HashMap<String, ()>,
    pub revision: u64,
    pub updating: bool,
    pub server_newer: bool,
}

impl State {
    pub fn new(connection: ConnectionState) -> Self {
        Self {
            connection,
            pairing: None,
            chats: Vec::new(),
            facts: CardFacts::default(),
            changes_at: HashMap::new(),
            agents: Vec::new(),
            confirmed: HashMap::new(),
            revision: 0,
            updating: false,
            server_newer: false,
        }
    }

    pub fn snapshot(&self, now: i64) -> InboxSnapshot {
        let (cards, shelf) = split_cards(&self.chats, &self.facts, now);

        InboxSnapshot {
            revision: self.revision,
            connection: self.connection,
            updating: self.updating,
            server_newer: self.server_newer,
            cards,
            shelf,
        }
    }

    pub fn project_name(&self, chat: &ConversationSummary) -> Option<String> {
        let id = chat.project_id?.to_string();

        self.facts.projects.get(&id).cloned()
    }

    pub fn chat(&self, id: &str) -> Option<&ConversationSummary> {
        self.chats
            .iter()
            .find(|chat| chat.conversation_id.to_string() == id)
    }

    /* everything tied to the server goes; the pairing too when asked */
    pub fn forget_server_data(&mut self) {
        self.chats.clear();
        self.facts = CardFacts::default();
        self.changes_at.clear();
        self.agents.clear();
        self.confirmed.clear();
        self.updating = false;
        self.server_newer = false;
    }
}

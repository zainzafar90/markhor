use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use markhor_contract::block::ConversationSummary;
use markhor_contract::usage_limits::AgentLimits;

use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::InboxSnapshot;
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::inbox::inbox_card::CardFacts;
use crate::inbox::inbox_snapshot::split_cards;
use crate::pair::pair_record::Pairing;
use crate::session::session_away_state::AwayState;
use crate::session::session_pinned::Cursor;
use crate::session::session_shared_settings::DemoShared;
use crate::wire::wire_transport::Transport;

pub struct State {
    pub connection: ConnectionState,
    pub pairing: Option<Pairing>,
    pub chats: Vec<ConversationSummary>,
    pub facts: CardFacts,
    pub changes_at: HashMap<String, u64>,
    pub agents: Vec<AgentLimits>,
    pub confirmed: HashMap<String, u64>,
    pub link: u64,
    pub marks: u64,
    pub needs_bump: bool,
    pub bump_tx: Option<UnboundedSender<()>>,
    pub epoch: u64,
    pub transport: Option<Arc<Transport>>,
    pub cursor: Option<Cursor>,
    pub stream: Option<JoinHandle<()>>,
    pub link_tx: watch::Sender<u64>,
    pub revision: u64,
    pub updating: bool,
    pub server_newer: bool,
    /* harnesses whose agent can steer a live turn */
    pub steer: Vec<markhor_contract::harness::Harness>,
    /* harnesses the server environment offers, in its order */
    pub harnesses: Vec<markhor_contract::harness::Harness>,
    /* the ACP agents the server environment lists */
    pub acp_agents: Vec<markhor_contract::acp_agent::AcpAgentInfo>,
    pub demo_firsts: HashMap<String, String>,
    pub environment_id: Option<markhor_contract::ids::EnvironmentId>,
    pub machine_name: Option<String>,
    /* changes on pairing start or end, not reconnects */
    pub pairing_gen: u64,
    pub away: AwayState,
    pub shelf: ShelfRule,
    pub demo_shared: DemoShared,
    /* chats whose next send skips idle compaction */
    pub skip_idle: HashSet<String>,
    /* from the server, not the cache */
    pub list_loaded: bool,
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
            link: 0,
            marks: 0,
            needs_bump: false,
            bump_tx: None,
            epoch: 0,
            transport: None,
            cursor: None,
            stream: None,
            link_tx: watch::channel(0).0,
            revision: 0,
            updating: false,
            server_newer: false,
            steer: Vec::new(),
            harnesses: Vec::new(),
            acp_agents: Vec::new(),
            demo_firsts: HashMap::new(),
            environment_id: None,
            machine_name: None,
            pairing_gen: 0,
            away: AwayState::default(),
            shelf: ShelfRule::default(),
            demo_shared: DemoShared::default(),
            skip_idle: HashSet::new(),
            list_loaded: false,
        }
    }

    pub fn snapshot(&mut self, now: i64) -> InboxSnapshot {
        let (cards, shelf) = split_cards(&self.chats, &self.facts, now, &self.shelf);

        InboxSnapshot {
            revision: self.revision,
            connection: self.connection,
            updating: self.updating,
            server_newer: self.server_newer,
            cards,
            shelf,
            away: self.away.summary(&self.chats, now),
            offline_servers: Vec::new(),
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

    pub fn forget_server_data(&mut self) {
        self.chats.clear();
        self.facts = CardFacts::default();
        self.changes_at.clear();
        self.agents.clear();
        self.harnesses.clear();
        self.acp_agents.clear();
        self.environment_id = None;
        self.machine_name = None;
        self.confirmed.clear();
        self.updating = false;
        self.server_newer = false;
        self.away = AwayState::default();
        self.list_loaded = false;
    }

    pub fn stop_stream(&mut self) {
        if let Some(task) = self.stream.take() {
            task.abort();
        }
    }

    /* transport, origin and generation change together */
    pub fn begin_pairing(
        &mut self,
        transport: Arc<Transport>,
        pairing: Pairing,
        fresh: bool,
    ) -> u64 {
        let epoch = self.begin_generation(Some(transport));

        if fresh {
            self.cursor = None;
            self.forget_server_data();
            self.pairing_gen += 1;
        }

        self.pairing = Some(pairing);

        epoch
    }

    pub fn begin_generation(&mut self, transport: Option<Arc<Transport>>) -> u64 {
        self.stop_stream();
        self.epoch += 1;
        self.transport = transport;
        self.invalidate_link();

        self.epoch
    }
}

use crate::ffi::ffi_records::{AgentKind, AskKind, ConnectionState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CardStatus {
    Queued,
    Working,
    NeedsYou,
    Done,
    Failed,
    Stopped,
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CardAsk {
    pub kind: AskKind,
    pub label: String,
    pub approval_id: Option<String>,
    pub question_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct CardChanges {
    pub added: u32,
    pub removed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InboxCard {
    pub id: String,
    pub server_id: String,
    /* only with more than one server */
    pub server_name: Option<String>,
    pub title: String,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub agent: AgentKind,
    pub status: CardStatus,
    pub steps_done: u32,
    pub steps_total: u32,
    pub active_at_ms: i64,
    pub waiting_since_ms: Option<i64>,
    pub ask: Option<CardAsk>,
    pub fail_reason: Option<String>,
    /* a message here never reached the agent */
    pub unsent_note: Option<String>,
    pub changes: Option<CardChanges>,
    pub unread: bool,
    pub pinned: bool,
    pub background_tasks: u32,
}

/* most urgent first; the order Catch up walks */
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, uniffi::Enum)]
pub enum AwayReason {
    Asked,
    Failed,
    Finished,
    Reported,
    Back,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AwayStop {
    pub id: String,
    pub server_id: String,
    pub reason: AwayReason,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AwaySummary {
    pub label: String,
    pub since_ms: i64,
    pub needs_you: u32,
    pub failed: u32,
    pub stops: Vec<AwayStop>,
}

/* no chat text: only which chat and how */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AttentionAlert {
    pub id: String,
    pub failed: bool,
    pub key: String,
    pub pairing_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InboxSnapshot {
    pub revision: u64,
    pub connection: ConnectionState,
    pub updating: bool,
    pub server_newer: bool,
    pub cards: Vec<InboxCard>,
    pub shelf: Vec<InboxCard>,
    pub away: Option<AwaySummary>,
    /* named only while another server is up */
    pub offline_servers: Vec<String>,
}

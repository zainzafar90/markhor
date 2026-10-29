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

/* a label from the list; never enough to decide on */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CardAsk {
    pub kind: AskKind,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct CardChanges {
    pub added: u32,
    pub removed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InboxCard {
    pub id: String,
    pub title: String,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub agent: AgentKind,
    pub status: CardStatus,
    /* 0 total: the agent made no plan */
    pub steps_done: u32,
    pub steps_total: u32,
    pub active_at_ms: i64,
    /* when this phone first saw it waiting */
    pub waiting_since_ms: Option<i64>,
    pub ask: Option<CardAsk>,
    pub fail_reason: Option<String>,
    pub changes: Option<CardChanges>,
    pub unread: bool,
    pub pinned: bool,
}

/* cards in triage order; the shelf is snoozed or settled chats */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InboxSnapshot {
    /* grows on every change */
    pub revision: u64,
    pub connection: ConnectionState,
    /* true while cached cards wait for the live list */
    pub updating: bool,
    /* an event or field this app does not know */
    pub server_newer: bool,
    pub cards: Vec<InboxCard>,
    pub shelf: Vec<InboxCard>,
}

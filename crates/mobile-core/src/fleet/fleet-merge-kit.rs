use crate::ffi::ffi_records::{AgentKind, ConnectionState};
use crate::ffi::ffi_records_inbox::{CardStatus, InboxCard, InboxSnapshot};
use crate::fleet::fleet_merge::ServerView;

pub fn card(id: &str, status: CardStatus, active: i64) -> InboxCard {
    InboxCard {
        id: id.into(),
        server_id: String::new(),
        server_name: None,
        title: id.into(),
        project_id: None,
        project_name: None,
        agent: AgentKind::Claude,
        status,
        steps_done: 0,
        steps_total: 0,
        active_at_ms: active,
        waiting_since_ms: None,
        ask: None,
        fail_reason: None,
        unsent_note: None,
        changes: None,
        unread: false,
        pinned: false,
        background_tasks: 0,
    }
}

pub fn snapshot(cards: Vec<InboxCard>) -> InboxSnapshot {
    InboxSnapshot {
        revision: 1,
        connection: ConnectionState::Connected,
        updating: false,
        server_newer: false,
        cards,
        shelf: Vec::new(),
        away: None,
        offline_servers: Vec::new(),
    }
}

pub fn view(id: &str, name: Option<&str>, cards: Vec<InboxCard>) -> ServerView {
    ServerView {
        id: id.into(),
        name: name.map(str::to_owned),
        connection: ConnectionState::Connected,
        snapshot: snapshot(cards),
    }
}

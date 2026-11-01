use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::{AwayStop, AwaySummary, InboxCard, InboxSnapshot};
use crate::inbox::inbox_order::{shelf_order, triage_order};

/* name is none with one server */
#[derive(Debug, Clone)]
pub struct ServerView {
    pub id: String,
    pub name: Option<String>,
    pub connection: ConnectionState,
    pub snapshot: InboxSnapshot,
}

fn rank(state: ConnectionState) -> u8 {
    match state {
        ConnectionState::Connected => 0,
        ConnectionState::Reconnecting => 1,
        ConnectionState::Connecting => 2,
        ConnectionState::Suspended => 3,
        ConnectionState::Offline => 4,
        ConnectionState::Unpaired => 5,
    }
}

pub fn merge_connection(states: &[ConnectionState]) -> ConnectionState {
    states
        .iter()
        .copied()
        .min_by_key(|state| rank(*state))
        .unwrap_or(ConnectionState::Unpaired)
}

fn stamped(cards: &[InboxCard], view: &ServerView) -> Vec<InboxCard> {
    cards
        .iter()
        .map(|card| InboxCard {
            server_id: view.id.clone(),
            server_name: view.name.clone(),
            ..card.clone()
        })
        .collect()
}

fn gather(views: &[ServerView], pick: impl Fn(&InboxSnapshot) -> &[InboxCard]) -> Vec<InboxCard> {
    views
        .iter()
        .flat_map(|view| stamped(pick(&view.snapshot), view))
        .collect()
}

fn offline_names(views: &[ServerView]) -> Vec<String> {
    let down = |view: &&ServerView| {
        matches!(
            view.connection,
            ConnectionState::Offline | ConnectionState::Reconnecting
        )
    };

    if !views
        .iter()
        .any(|view| view.connection == ConnectionState::Connected)
    {
        return Vec::new();
    }

    views
        .iter()
        .filter(down)
        .filter_map(|view| view.name.clone())
        .collect()
}

fn merge_away(views: &[ServerView]) -> Option<AwaySummary> {
    let held = || {
        views
            .iter()
            .filter_map(|view| view.snapshot.away.as_ref().map(|away| (view, away)))
    };
    let earliest = held().min_by_key(|(_, away)| away.since_ms)?.1;
    let mut stops: Vec<AwayStop> = held()
        .flat_map(|(view, away)| {
            away.stops.iter().map(|stop| AwayStop {
                server_id: view.id.clone(),
                ..stop.clone()
            })
        })
        .collect();

    stops.sort_by_key(|stop| stop.reason);

    Some(AwaySummary {
        label: earliest.label.clone(),
        since_ms: earliest.since_ms,
        needs_you: held().map(|(_, away)| away.needs_you).sum(),
        failed: held().map(|(_, away)| away.failed).sum(),
        stops,
    })
}

pub fn merge_inbox(views: &[ServerView]) -> InboxSnapshot {
    let mut cards = gather(views, |snapshot| &snapshot.cards);
    let mut shelf = gather(views, |snapshot| &snapshot.shelf);
    let states: Vec<ConnectionState> = views.iter().map(|view| view.connection).collect();

    triage_order(&mut cards);
    shelf_order(&mut shelf);

    InboxSnapshot {
        revision: views.iter().map(|view| view.snapshot.revision).sum(),
        connection: merge_connection(&states),
        updating: views.iter().any(|view| view.snapshot.updating),
        server_newer: views.iter().any(|view| view.snapshot.server_newer),
        cards,
        shelf,
        away: merge_away(views),
        offline_servers: offline_names(views),
    }
}

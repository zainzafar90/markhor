use std::sync::Arc;

use markhor_contract::event::EventEnvelope;

use super::session_core::Session;
use super::session_demo_kit::demo;
use super::session_events::LiveEvents;
use crate::ffi::ffi_records::ConnectionState;
use crate::stream::stream_source::{Resync, StreamEvents};

const TODOS: &str = include_str!("../../../contract/fixtures/event-run-todos.json");
const USAGE: &str = include_str!("../../../contract/fixtures/event-usage-limits-observed.json");
const RESOLVED: &str = include_str!("../../../contract/fixtures/event-run-approval-resolved.json");

type Seen = (
    ConnectionState,
    u64,
    bool,
    usize,
    usize,
    u64,
    u64,
    usize,
    Option<u64>,
);

fn observe(session: &Session) -> Seen {
    let state = session.lock();

    (
        state.connection,
        state.revision,
        state.server_newer,
        state.agents.len(),
        state.facts.steps.len(),
        state.link,
        state.marks,
        state.confirmed.len(),
        state.cursor.map(|cursor| cursor.seq),
    )
}

fn envelope(text: &str) -> EventEnvelope {
    serde_json::from_str(text).unwrap()
}

fn fire_every_callback(old: &LiveEvents) {
    old.on_connection(ConnectionState::Offline);
    old.on_connection(ConnectionState::Connected);
    old.on_event(envelope(TODOS));
    old.on_event(envelope(USAGE));
    old.on_event(envelope(RESOLVED));
    old.on_unknown_event();
    old.on_resync(Resync::ServerAsked);
}

#[tokio::test]
async fn a_stale_callback_after_unpair_changes_nothing() {
    let session = demo().await;
    let old = LiveEvents(session.clone(), session.lock().epoch);

    session.forget().unwrap();

    let before = observe(&session);

    fire_every_callback(&old);

    assert_eq!(observe(&session), before);
    assert_eq!(session.lock().connection, ConnectionState::Unpaired);
}

#[tokio::test]
async fn a_stale_callback_after_a_re_pair_changes_nothing() {
    let session = demo().await;
    let old = LiveEvents(session.clone(), session.lock().epoch);

    session.enter_demo().unwrap();
    session.settle_now().await;

    let before = observe(&session);

    fire_every_callback(&old);

    assert_eq!(observe(&session), before);
    assert_eq!(session.lock().connection, ConnectionState::Connected);
}

#[tokio::test]
async fn a_current_callback_still_applies() {
    let session = demo().await;
    let live = LiveEvents(Arc::clone(&session), session.lock().epoch);
    let before = observe(&session);

    live.on_event(envelope(TODOS));
    live.on_unknown_event();

    let after = observe(&session);

    assert!(after.4 > before.4, "the plan was recorded");
    assert!(after.2, "the newer-server flag was set");
}

#[tokio::test]
async fn preview_and_claim_refuse_a_direct_token_link_without_echoing_it() {
    let session = demo().await;
    let link = "https://mac.ts.net/#token=OWNER_SECRET_1";
    let preview = session.preview(link).unwrap_err();
    let claim = session.claim(link).await.unwrap_err();

    for error in [preview, claim] {
        assert!(matches!(
            error,
            crate::ffi::ffi_error::CoreError::Invalid { .. }
        ));
        assert!(
            error
                .to_string()
                .contains("This link is for this computer only")
        );
        assert!(!error.to_string().contains("OWNER_SECRET_1"));
    }
}

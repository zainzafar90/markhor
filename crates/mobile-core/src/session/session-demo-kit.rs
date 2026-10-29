use std::sync::Arc;

use tokio::runtime::Handle;

use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_records_inbox::InboxCard;
use crate::ffi::ffi_traits::ClientListener;
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;

struct Quiet;

impl ClientListener for Quiet {
    fn on_change(&self, _scope: ChangeScope) {}
}

pub async fn demo() -> Arc<Session> {
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::demo(Handle::current(), notifier).unwrap();

    session.refresh_all().await.unwrap();
    session.settle_now().await;
    session
}

pub fn cards(session: &Session) -> Vec<InboxCard> {
    session.lock().snapshot(now_ms()).cards
}

pub fn card_titled(session: &Session, title: &str) -> InboxCard {
    let state = session.lock().snapshot(now_ms());

    state
        .cards
        .into_iter()
        .chain(state.shelf)
        .find(|card| card.title == title)
        .unwrap()
}

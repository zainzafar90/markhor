use zenro_contract::event::Event;
use zenro_contract::pull_request_facts::{PrPart, PrUpdated};

use crate::journal::append::{append_project, now};
use crate::store::handle::Store;

pub const ALL_PARTS: [PrPart; 4] = [
    PrPart::Header,
    PrPart::Checks,
    PrPart::Conversation,
    PrPart::Files,
];

/* a lost event never fails the read */
pub async fn announce(store: &Store, repo: String, number: u64, head: Option<String>) {
    let meta = store.meta();
    let event = Event::PrUpdated(PrUpdated {
        repo,
        number,
        head,
        parts: ALL_PARTS.to_vec(),
    });
    let written = store
        .write(move |tx| append_project(tx, meta, &now(tx)?, event).map(|_| ()))
        .await;

    if let Err(error) = written {
        tracing::warn!(number, %error, "could not journal pr.updated");
    }
}

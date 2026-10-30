use std::sync::Arc;

use crate::cache::cache_outbox::StoredSend;
use crate::session::session_core::{Pinned, Session};
use crate::wire::wire_transport::Transport;

/* the pairing facts one delivery decision needs, read under one session lock */
pub(crate) struct View {
    fresh: bool,
    pub(crate) pairing_gen: u64,
    epoch: u64,
    origin: String,
    pairing_id: String,
    transport: Option<Arc<Transport>>,
}

impl View {
    /* pure: safe inside the outbox lock */
    pub(crate) fn pin(&self, record: &StoredSend) -> Option<Pinned> {
        let same =
            self.fresh && self.origin == record.origin && self.pairing_id == record.pairing_id;

        Some(Pinned {
            transport: self.transport.clone().filter(|_| same)?,
            epoch: self.epoch,
        })
    }
}

impl Session {
    /* epoch is the credential generation: claim, unpair, wipe and attach bump it */
    pub(crate) fn generation_is(&self, epoch: u64) -> bool {
        self.lock().epoch == epoch
    }

    /* read before any outbox lock; revalidate with `view_is_current` after */
    pub(crate) fn view(&self, wanted_gen: u64) -> View {
        let state = self.lock();
        let (origin, pairing_id) = state
            .pairing
            .as_ref()
            .map(|each| (each.origin.clone(), each.pairing_id.clone()))
            .unwrap_or_default();

        View {
            fresh: state.pairing_gen == wanted_gen && state.pairing.is_some(),
            pairing_gen: state.pairing_gen,
            epoch: state.epoch,
            origin,
            pairing_id,
            transport: state.transport.clone(),
        }
    }

    pub(crate) fn view_is_current(&self, view: &View) -> bool {
        let state = self.lock();

        state.epoch == view.epoch && state.pairing_gen == view.pairing_gen
    }

    pub(crate) fn pinned_for(&self, record: &StoredSend, pairing_gen: u64) -> Option<Pinned> {
        self.view(pairing_gen).pin(record)
    }
}

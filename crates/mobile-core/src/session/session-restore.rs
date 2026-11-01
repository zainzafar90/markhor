use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::pair::pair_policy::require_secure_server;
use crate::pair::pair_record::Pairing;
use crate::session::session_core::Session;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_transport::Transport;

/* warm: a stream ran before */
pub(crate) enum Restored {
    Attached { warm: bool, epoch: u64 },
    Unpaired,
    Refused,
}

pub(crate) enum Restoring {
    Owed(CoreError),
    Unreadable(CoreError),
}

impl Session {
    /* load and attach as one section */
    pub(crate) fn restore(self: &Arc<Self>) -> Result<Restored, Restoring> {
        let _pairing = self.pairing_lock();
        let seen = self.lock().epoch;

        self.settle_owed_locked().map_err(Restoring::Owed)?;

        match self.load_locked().map_err(Restoring::Unreadable)? {
            None => Ok(Restored::Unpaired),
            Some(pairing) => Ok(self.attach_locked(pairing, seen)),
        }
    }

    /* inside the pairing lock */
    fn attach_locked(self: &Arc<Self>, pairing: Pairing, seen: u64) -> Restored {
        let (Some(client), Some(token)) = (self.client.clone(), pairing.token.clone()) else {
            return Restored::Refused;
        };

        if !self.restorable(&pairing.origin) {
            tracing::warn!("saved server is not https; unpairing");

            if let Some(Err(error)) = self.unpair_locked(None) {
                tracing::warn!(class = error.class(), "could not clear the saved pairing");
            }

            return Restored::Refused;
        }

        let http = HttpTransport::new(client, pairing.origin.clone(), token);
        let pairing_id = pairing.pairing_id.clone();
        let mut state = self.lock();

        if state.epoch != seen {
            tracing::info!(class = "stale_generation", "a stale attach was ignored");

            return Restored::Refused;
        }

        let warm = state.cursor.is_some();
        let origin = pairing.origin.clone();
        let epoch = state.begin_pairing(Arc::new(Transport::Http(http)), pairing, false);

        /* session lock first, outbox second */
        self.outbox.open_for(&pairing_id);
        drop(state);

        if let Err(error) = self.outbox.rehome(&pairing_id, &origin) {
            tracing::warn!(class = error.class(), "could not move kept sends");
        }

        self.cache.begin(epoch);
        self.chat_cache.begin(epoch);

        Restored::Attached { warm, epoch }
    }

    fn restorable(&self, origin: &str) -> bool {
        url::Url::parse(origin)
            .is_ok_and(|url| require_secure_server(&url, self.options.allow_loopback_http).is_ok())
    }
}

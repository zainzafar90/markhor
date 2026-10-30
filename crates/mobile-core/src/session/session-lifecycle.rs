use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::pair::pair_policy::require_secure_server;
use crate::session::session_core::Session;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_transport::Transport;

impl Session {
    pub fn resume(self: &Arc<Self>) {
        if self.demo {
            self.set_connection(ConnectionState::Connected);
            self.note_return();
            self.request_refresh(0);

            return;
        }

        if let Err(error) = self.settle_owed_wipe() {
            tracing::warn!(class = error.class(), "an earlier wipe is still owed");
            self.set_connection(ConnectionState::Unpaired);

            return;
        }

        match self.load_pairing() {
            Ok(None) => self.set_connection(ConnectionState::Unpaired),
            Ok(Some(pairing)) => {
                self.connect(pairing);
                self.reopen_stalled();
                self.wake_delivery();
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not read the saved pairing");
                self.set_connection(ConnectionState::Offline);
            }
        }
    }

    fn connect(self: &Arc<Self>, pairing: crate::pair::pair_record::Pairing) {
        let Some(warm) = self.attach(pairing) else {
            return;
        };

        if !warm {
            self.paint_cache();
            self.set_connection(ConnectionState::Connecting);
        }

        self.note_return();
        self.start_stream(warm);
    }

    /* transport and caches for a pairing; whether a stream already ran */
    pub(crate) fn attach(
        self: &Arc<Self>,
        pairing: crate::pair::pair_record::Pairing,
    ) -> Option<bool> {
        let (client, token) = (self.client.clone()?, pairing.token.clone()?);

        if !self.restorable(&pairing.origin) {
            tracing::warn!("saved server is not https; unpairing");

            if let Err(error) = self.forget() {
                tracing::warn!(class = error.class(), "could not clear the saved pairing");
            }

            return None;
        }

        let warm = self.lock().cursor.is_some();
        let http = HttpTransport::new(client, pairing.origin.clone(), token);
        let pairing_id = pairing.pairing_id.clone();
        let epoch = self
            .lock()
            .begin_pairing(Arc::new(Transport::Http(http)), pairing, false);

        self.outbox.open_for(&pairing_id);

        self.cache.begin(epoch);
        self.chat_cache.begin(epoch);

        Some(warm)
    }

    fn restorable(&self, origin: &str) -> bool {
        url::Url::parse(origin)
            .is_ok_and(|url| require_secure_server(&url, self.options.allow_loopback_http).is_ok())
    }

    pub fn suspend(&self) {
        if self.lock().connection == ConnectionState::Unpaired {
            return;
        }

        self.note_leave();
        self.remember_attention();
        self.stop_stream();

        if let Err(error) = self.drafts.flush() {
            tracing::warn!(class = error.class(), "could not save drafts");
        }

        self.set_connection(ConnectionState::Suspended);
    }

    pub async fn refresh(self: &Arc<Self>) -> Result<(), CoreError> {
        self.refresh_all().await
    }
}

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
            self.request_refresh(0);

            return;
        }

        match self.load_pairing() {
            Ok(None) => self.set_connection(ConnectionState::Unpaired),
            Ok(Some(pairing)) => {
                self.connect(pairing);
                self.restore_outbox();
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not read the saved pairing");
                self.set_connection(ConnectionState::Offline);
            }
        }
    }

    fn connect(self: &Arc<Self>, pairing: crate::pair::pair_record::Pairing) {
        let (Some(client), Some(token)) = (self.client.clone(), pairing.token.clone()) else {
            return;
        };

        if !self.restorable(&pairing.origin) {
            tracing::warn!("saved server is not https; unpairing");

            if let Err(error) = self.forget() {
                tracing::warn!(class = error.class(), "could not clear the saved pairing");
            }

            return;
        }

        let warm = self.lock().cursor.is_some();
        let http = HttpTransport::new(client, pairing.origin.clone(), token);

        let epoch = self.install(Some(Arc::new(Transport::Http(http))));

        self.cache.begin(epoch);
        self.chat_cache.begin(epoch);
        self.lock().pairing = Some(pairing);

        if !warm {
            self.paint_cache();
            self.set_connection(ConnectionState::Connecting);
        }

        self.start_stream(warm);
    }

    fn restorable(&self, origin: &str) -> bool {
        url::Url::parse(origin)
            .is_ok_and(|url| require_secure_server(&url, self.options.allow_loopback_http).is_ok())
    }

    pub fn suspend(&self) {
        if self.lock().connection == ConnectionState::Unpaired {
            return;
        }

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

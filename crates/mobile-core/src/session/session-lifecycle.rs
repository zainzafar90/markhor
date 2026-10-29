use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_core::Session;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_transport::Transport;

impl Session {
    /* foreground: reopen what was open; paired or not shows at once */
    pub fn resume(self: &Arc<Self>) {
        if self.demo {
            self.set_connection(ConnectionState::Connected);
            self.request_refresh(0);

            return;
        }

        match self.load_pairing() {
            Ok(None) => self.set_connection(ConnectionState::Unpaired),
            Ok(Some(pairing)) => self.connect(pairing),
            Err(error) => {
                tracing::warn!(%error, "could not read the saved pairing");
                self.set_connection(ConnectionState::Offline);
            }
        }
    }

    /* a warm stream resumes from its last seq; a cold start paints the cache */
    fn connect(self: &Arc<Self>, pairing: crate::pair::pair_record::Pairing) {
        let (Some(client), Some(token)) = (self.client.clone(), pairing.token.clone()) else {
            return;
        };
        let warm = self.cursor.lock().is_ok_and(|cursor| cursor.is_some());
        let http = HttpTransport::new(client, pairing.origin.clone(), token);

        self.set_transport(Some(Arc::new(Transport::Http(http))));
        self.lock().pairing = Some(pairing);

        if !warm {
            self.paint_cache();
            self.set_connection(ConnectionState::Connecting);
        }

        self.start_stream(warm);
    }

    /* background: no socket while suspended */
    pub fn suspend(&self) {
        if self.lock().connection == ConnectionState::Unpaired {
            return;
        }

        self.stop_stream();
        self.set_connection(ConnectionState::Suspended);
    }

    pub async fn refresh(self: &Arc<Self>) -> Result<(), CoreError> {
        self.refresh_all().await
    }
}

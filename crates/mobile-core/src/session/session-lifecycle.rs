use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_core::Session;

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
            Ok(Some(pairing)) => {
                self.lock().pairing = Some(pairing);
                self.set_connection(ConnectionState::Offline);
            }
            Err(error) => {
                tracing::warn!(%error, "could not read the saved pairing");
                self.set_connection(ConnectionState::Offline);
            }
        }
    }

    /* background: no socket while suspended */
    pub fn suspend(&self) {
        if self.lock().connection != ConnectionState::Unpaired {
            self.set_connection(ConnectionState::Suspended);
        }
    }

    pub async fn refresh(self: &Arc<Self>) -> Result<(), CoreError> {
        self.refresh_all().await
    }
}

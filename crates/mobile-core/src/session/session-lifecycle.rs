use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_core::Session;
use crate::session::session_restore::{Restored, Restoring};

impl Session {
    pub fn resume(self: &Arc<Self>) {
        if self.demo {
            self.set_connection(ConnectionState::Connected);
            self.note_return();
            self.request_refresh(0);

            return;
        }

        match self.restore() {
            Ok(Restored::Attached { warm, epoch }) => {
                self.connect(warm, epoch);
                self.reopen_stalled();
                self.wake_delivery();
            }
            Ok(Restored::Unpaired) => self.set_connection(ConnectionState::Unpaired),
            Ok(Restored::Refused) => {}
            Err(Restoring::Owed(error)) => {
                tracing::warn!(class = error.class(), "an earlier wipe is still owed");
                self.set_connection(ConnectionState::Unpaired);
            }
            Err(Restoring::Unreadable(error)) => {
                tracing::warn!(class = error.class(), "could not read the saved pairing");
                self.set_connection(ConnectionState::Offline);
            }
        }
    }

    /* a pairing that changed since the attach is not this resume's to start */
    fn connect(self: &Arc<Self>, warm: bool, epoch: u64) {
        if !self.generation_is(epoch) {
            tracing::info!(class = "stale_generation", "a stale resume was ignored");

            return;
        }

        if !warm {
            self.paint_cache();
            self.set_connection(ConnectionState::Connecting);
        }

        self.note_return();
        self.start_stream(warm);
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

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

    /* a changed pairing is not this resume's */
    fn connect(self: &Arc<Self>, warm: bool, epoch: u64) {
        if !warm {
            self.paint_cache_if(epoch);
            self.set_connection_if(Some(epoch), ConnectionState::Connecting);
        }

        self.note_return_if(epoch);
        self.start_stream_if(warm, epoch);
    }

    /* reopen_stalled stays out: a flap must not resend */
    pub fn network_changed(self: &Arc<Self>) {
        if self.demo || self.lock().connection == ConnectionState::Unpaired {
            return;
        }

        self.start_stream(true);
        self.wake_delivery();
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

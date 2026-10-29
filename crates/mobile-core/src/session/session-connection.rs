use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::session::session_core::Session;
use crate::session::session_state::State;

impl Session {
    pub fn set_connection(&self, connection: ConnectionState) {
        self.set_connection_if(None, connection);
    }

    pub fn set_connection_if(&self, epoch: Option<u64>, connection: ConnectionState) {
        let changed = {
            let mut state = self.lock();

            if epoch.is_some_and(|epoch| state.epoch != epoch) {
                return;
            }

            let changed = state.connection != connection;

            if changed {
                state.connection = connection;
                state.revision += 1;
                state.invalidate_link();
            }

            changed
        };

        if changed {
            self.notifier.notify(ChangeScope::Connection);
            self.notifier.notify(ChangeScope::Inbox);
        }
    }

    pub fn mutate_if<R>(&self, epoch: u64, change: impl FnOnce(&mut State) -> R) -> Option<R> {
        let mut state = self.lock();

        (state.epoch == epoch).then(|| change(&mut state))
    }

    pub fn touch(&self) {
        self.lock().revision += 1;
        self.notifier.notify(ChangeScope::Inbox);
        self.chat_list_changed();
    }
}

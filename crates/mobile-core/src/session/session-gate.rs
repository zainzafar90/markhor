use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_ask::AllowBlock;
use crate::inbox::inbox_ask::allow_rule;
use crate::session::session_state::State;

impl State {
    pub fn invalidate_link(&mut self) {
        self.link += 1;
        self.confirmed.clear();
        self.link_tx.send_replace(self.link);
    }

    pub fn confirm(
        &mut self,
        approval: &str,
        started_on: u64,
        summary_bytes: usize,
    ) -> (bool, Option<AllowBlock>) {
        let live = self.connection == ConnectionState::Connected && self.link == started_on;
        let (can_allow, blocked) = allow_rule(summary_bytes, live);

        if can_allow {
            self.confirmed.insert(approval.to_owned(), self.link);
        } else {
            self.confirmed.remove(approval);
        }

        (can_allow, blocked)
    }

    pub fn take_confirmation(&mut self, approval: &str) -> bool {
        let shown_on = self.confirmed.remove(approval);

        self.connection == ConnectionState::Connected && shown_on == Some(self.link)
    }
}

#[cfg(test)]
#[path = "session-gate-tests.rs"]
mod tests;

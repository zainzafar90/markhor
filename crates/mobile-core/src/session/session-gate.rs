use std::sync::Arc;

use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_ask::AllowBlock;
use crate::inbox::inbox_ask::allow_rule;
use crate::session::session_core::Session;
use crate::session::session_state::State;

impl State {
    pub fn invalidate_link(&mut self) {
        self.marks += 1;
        self.needs_bump = true;
        self.confirmed.clear();
        self.link_tx.send_replace(self.marks);

        if let Some(bump) = &self.bump_tx {
            let _ = bump.send(());
        }
    }

    pub fn apply_bump(&mut self) {
        if self.needs_bump {
            self.needs_bump = false;
            self.link += 1;
        }
    }

    pub fn confirm(
        &mut self,
        approval: &str,
        started_on: u64,
        summary_bytes: usize,
    ) -> (bool, Option<AllowBlock>) {
        let live = self.connection == ConnectionState::Connected
            && self.link == started_on
            && !self.needs_bump;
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

        self.connection == ConnectionState::Connected
            && !self.needs_bump
            && shown_on == Some(self.link)
    }
}

pub(crate) async fn settle_loop(
    session: std::sync::Weak<Session>,
    mut bumps: tokio::sync::mpsc::UnboundedReceiver<()>,
) {
    while bumps.recv().await.is_some() {
        let Some(session) = session.upgrade() else {
            return;
        };
        let gate = Arc::clone(&session.gate);
        let _write = gate.write().await;

        session.lock().apply_bump();
    }
}

#[cfg(test)]
#[path = "session-gate-tests.rs"]
mod tests;

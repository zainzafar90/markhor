use std::sync::{Arc, Weak};

use crate::sync::poison_lock::lock;
use crate::terminal::session::Session;

/* one attached stream; dropping it re-fits the shell */
pub struct SizeGuard {
    session: Weak<Session>,
    key: String,
}

impl Session {
    pub fn attach(self: &Arc<Self>, key: &str) -> SizeGuard {
        lock(&self.viewers).attach(key);

        SizeGuard {
            session: Arc::downgrade(self),
            key: key.to_owned(),
        }
    }

    pub fn resize_for(&self, key: &str, cols: u16, rows: u16) -> Result<(), String> {
        let target = lock(&self.viewers).settle(key, (cols, rows));

        match target {
            Some((cols, rows)) => self.resize(cols, rows),
            None => Ok(()),
        }
    }

    fn detach(&self, key: &str) {
        let target = {
            let mut viewers = lock(&self.viewers);

            viewers.detach(key);
            viewers.shared()
        };

        let Some((cols, rows)) = target else {
            return;
        };

        if (cols, rows) == *lock(&self.size) {
            return;
        }

        if let Err(error) = self.resize(cols, rows) {
            tracing::warn!(terminal_id = %self.id, %error, "terminal re-fit failed");
        }
    }
}

impl Drop for SizeGuard {
    fn drop(&mut self) {
        if let Some(session) = self.session.upgrade() {
            session.detach(&self.key);
        }
    }
}

#[cfg(test)]
#[path = "terminal-session-size-tests.rs"]
mod tests;

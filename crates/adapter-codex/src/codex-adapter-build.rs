use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::watch;

use super::CodexAdapter;
use crate::launch::{BINARY_ENV, configured_binary};
use crate::notes_slot::NoteSlot;
use crate::owner::ProcessOwner;
use crate::session_store::CodexSessions;
use crate::timeouts::Timeouts;

impl CodexAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
            parking: Arc::default(),
            sessions: CodexSessions::from_env(),
            start_owner: None,
            notes: NoteSlot::default(),
        }
    }

    /* cold prompt waits for group record */
    pub fn with_start_owner(mut self, owner: ProcessOwner) -> Self {
        self.start_owner = Some(owner);

        self
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }

    pub fn with_codex_home(mut self, home: PathBuf) -> Self {
        self.sessions.root = Some(home);

        self
    }
}

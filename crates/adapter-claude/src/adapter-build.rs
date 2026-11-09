use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::watch;

use super::ClaudeAdapter;
use crate::claude_binary::{BINARY_ENV, configured_binary};
use crate::process_owner::ProcessOwner;
use crate::session_store::ClaudeSessions;
use crate::timeouts::Timeouts;
use crate::transcript::{CONFIG_DIR_ENV, default_config_root};

impl ClaudeAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());
        let config_root =
            default_config_root(std::env::var_os(CONFIG_DIR_ENV), std::env::var_os("HOME"));

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            sessions: ClaudeSessions {
                root: config_root.clone(),
            },
            config_root,
            shutdown,
            parking: Arc::default(),
            process_owner: None,
            start_owner: None,
            notes: Arc::default(),
        }
    }

    pub fn with_config_root(mut self, config_root: PathBuf) -> Self {
        self.sessions.root = Some(config_root.clone());
        self.config_root = Some(config_root);

        self
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }

    pub fn with_process_owner(mut self, owner: ProcessOwner) -> Self {
        self.process_owner = Some(owner);

        self
    }

    /* a cold agent's prompt waits for its group's record */
    pub fn with_start_owner(mut self, owner: ProcessOwner) -> Self {
        self.start_owner = Some(owner);

        self
    }
}

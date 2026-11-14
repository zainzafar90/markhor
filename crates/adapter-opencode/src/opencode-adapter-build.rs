use std::path::PathBuf;
use std::sync::Arc;

use markhor_contract::adapter::AdapterError;
use tokio::runtime::Handle;
use tokio::sync::watch;

use super::OpenCodeAdapter;
use crate::launch::{BINARY_ENV, configured_binary, resolve_binary};
use crate::server::{ServerSlot, Starting};
use crate::session_store::OpenCodeSessions;
use crate::timeouts::Timeouts;

impl OpenCodeAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
            server: ServerSlot::new(timeouts.start, timeouts.server_idle),
            sessions: OpenCodeSessions::from_env(),
            watching: Arc::default(),
        }
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }

    pub(super) fn server_for(&self, cwd: &str) -> Result<(Handle, Starting), AdapterError> {
        let binary = resolve_binary(&self.binary, std::env::var_os("PATH"))?;

        let runtime = Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let server = self
            .server
            .ensure(&binary, cwd)
            .map_err(AdapterError::Spawn)?;

        Ok((runtime, server))
    }
}

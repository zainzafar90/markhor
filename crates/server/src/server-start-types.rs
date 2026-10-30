use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderValue;
use markhor_adapter_fake::Barriers;
use tokio::sync::watch;

use crate::adapter_select::Adapters;
use crate::agent_cli::config::AgentCliConfig;
use crate::dispatch::active_runs::ActiveRuns;
use crate::project::paths::WorkspaceRoots;
use crate::server_drains::Drains;
use crate::store::lock::DataDirLock;
use crate::terminal::config::TerminalConfig;
use crate::warm::chats::WarmChats;

pub struct ServerConfig {
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub web_dir: Option<PathBuf>,
    pub dev_origins: Vec<HeaderValue>,
    pub adapters: Adapters,
    pub barriers: Arc<Barriers>,
    pub reconcile_timeout: Duration,
    pub roots: WorkspaceRoots,
    pub terminal: TerminalConfig,
    pub agent_cli: AgentCliConfig,
}

pub struct RunningServer {
    pub addr: SocketAddr,
    pub(crate) token: String,
    pub(crate) shutdown: watch::Sender<bool>,
    pub(crate) active_runs: Arc<ActiveRuns>,
    pub(crate) warm: Arc<WarmChats>,
    pub(crate) drains: Drains,
    pub(crate) _lock: DataDirLock,
}

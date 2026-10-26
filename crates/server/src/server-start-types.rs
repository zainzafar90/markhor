use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderValue;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use zenro_adapter_fake::Barriers;

use crate::adapter_select::Adapters;
use crate::agent_cli::config::AgentCliConfig;
use crate::dispatch::active_runs::ActiveRuns;
use crate::project::paths::WorkspaceRoots;
use crate::scripts::runner::ScriptRunner;
use crate::store::lock::DataDirLock;
use crate::terminal::config::TerminalConfig;
use crate::terminal::registry::Terminals;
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
    pub(crate) serve: JoinHandle<std::io::Result<()>>,
    pub(crate) agent_tools: JoinHandle<std::io::Result<()>>,
    pub(crate) scheduler: JoinHandle<()>,
    pub(crate) reconcile: JoinHandle<()>,
    pub(crate) worktrees: JoinHandle<()>,
    pub(crate) warm: Arc<WarmChats>,
    pub(crate) reaper: JoinHandle<()>,
    pub(crate) scripts: ScriptRunner,
    pub(crate) terminals: Terminals,
    pub(crate) _lock: DataDirLock,
}

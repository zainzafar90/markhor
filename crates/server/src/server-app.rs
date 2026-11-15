use std::path::PathBuf;
use std::sync::Arc;

use markhor_adapter_fake::Barriers;
use markhor_contract::ids::EnvironmentId;
use tokio::sync::{Notify, watch};

use crate::access::device_seen::SeenBook;
use crate::access::proof_keys::DeviceProofs;
use crate::access::rate_limit::RateLimiter;
use crate::access::rate_limit_keyed::KeyedLimiter;
use crate::access::token::AccessToken;
use crate::account::service::Accounts;
use crate::agent_cli::state::AgentCli;
use crate::antigravity::service::Antigravity;
use crate::attachment::upload::Uploads;
use crate::checkpoint::Checkpoints;
use crate::command::submit::SubmitContext;
use crate::composer::catalog::CommandCatalog;
use crate::dispatch::folder_locks::FolderLocks;
use crate::files::cache::FileCache;
use crate::files::edits_switch::FileEdits;
use crate::files::media_links::MediaLinks;
use crate::files::writers::FileWriters;
use crate::mcp::sessions::McpSessions;
use crate::models::catalog::ModelCatalog;
use crate::pages::links::PageLinks;
use crate::peer::client::PeerClient;
use crate::preview::registry::Previews;
use crate::project::clone_slots::CloneSlots;
use crate::project::paths::WorkspaceRoots;
use crate::project_search::index_store::IndexStore;
use crate::pull_request::state::PrCaches;
use crate::push::hub::PushHub;
use crate::rewind::Rewinds;
use crate::scripts::runner::ScriptRunner;
use crate::store::handle::Store;
use crate::terminal::registry::Terminals;
use crate::transfer::running::Running;
use crate::update::service::Updates;
use crate::usage::limits_probe::LimitsProbe;
use crate::warm::chats::WarmChats;
use crate::worktree::ctx::WorktreeCtx;

pub struct App {
    pub store: Store,
    pub data_dir: PathBuf,
    pub submit: SubmitContext,
    pub scheduler: Arc<Notify>,
    pub schedule_wake: Arc<Notify>,
    pub folder_locks: Arc<FolderLocks>,
    pub token: AccessToken,
    pub limiter: RateLimiter,
    pub pair_limiter: RateLimiter,
    pub link_limiter: RateLimiter,
    pub device_limiter: KeyedLimiter,
    pub seen: SeenBook,
    pub proofs: DeviceProofs,
    pub peer_client: PeerClient,
    pub shutdown: watch::Receiver<bool>,
    pub roots: WorkspaceRoots,
    pub barriers: Arc<Barriers>,
    pub models: ModelCatalog,
    pub limits_probe: LimitsProbe,
    pub warm: Arc<WarmChats>,
    pub push: Arc<PushHub>,
    pub scripts: ScriptRunner,
    pub files: FileCache,
    pub file_edits: FileEdits,
    pub file_writers: FileWriters,
    pub media_links: MediaLinks,
    pub page_links: PageLinks,
    pub search_index: IndexStore,
    pub commands: Arc<CommandCatalog>,
    pub uploads: Uploads,
    pub checkpoints: Checkpoints,
    pub rewinds: Rewinds,
    pub pull_requests: PrCaches,
    pub terminals: Terminals,
    pub agent_cli: Arc<AgentCli>,
    pub antigravity: Arc<Antigravity>,
    pub accounts: Arc<Accounts>,
    pub previews: Previews,
    pub local_only: bool,
    pub mcp: McpSessions,
    pub transfers: Running,
    pub clones: CloneSlots,
    pub worktrees: WorktreeCtx,
    pub updates: Arc<Updates>,
    pub listening: crate::tailnet::loopback::Listening,
}

impl App {
    pub fn environment_id(&self) -> EnvironmentId {
        self.store.meta().environment_id
    }
}

use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::{Notify, watch};
use zenro_adapter_fake::Barriers;
use zenro_contract::ids::EnvironmentId;

use crate::access::rate_limit::RateLimiter;
use crate::access::token::AccessToken;
use crate::command::submit::SubmitContext;
use crate::models::catalog::ModelCatalog;
use crate::peer::client::PeerClient;
use crate::project::paths::WorkspaceRoots;
use crate::push::hub::PushHub;
use crate::store::handle::Store;
use crate::usage::limits_probe::LimitsProbe;
use crate::warm::chats::WarmChats;

pub struct App {
    pub store: Store,
    pub data_dir: PathBuf,
    pub submit: SubmitContext,
    pub scheduler: Arc<Notify>,
    pub token: AccessToken,
    pub limiter: RateLimiter,
    pub pair_limiter: RateLimiter,
    pub peer_client: PeerClient,
    pub shutdown: watch::Receiver<bool>,
    pub roots: WorkspaceRoots,
    pub barriers: Arc<Barriers>,
    pub models: ModelCatalog,
    pub limits_probe: LimitsProbe,
    pub warm: Arc<WarmChats>,
    pub push: Arc<PushHub>,
}

impl App {
    pub fn environment_id(&self) -> EnvironmentId {
        self.store.meta().environment_id
    }
}

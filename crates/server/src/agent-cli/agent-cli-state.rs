use std::sync::Arc;
use std::time::Instant;

use markhor_contract::agent_cli::AgentCliView;
use markhor_contract::harness::Harness;
use tokio::sync::{Mutex as AsyncMutex, Notify};

use crate::adapter_select::Adapters;
use crate::agent_cli::cache::ProbeCache;
use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::latest::LatestVersions;
use crate::agent_cli::probe::probe_agent;
use crate::agent_cli::update_state::Updates;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

pub struct AgentCli {
    pub(super) config: AgentCliConfig,
    pub(super) cache: ProbeCache,
    pub(super) latest: LatestVersions,
    pub updates: Updates,
    pub(super) admission: AsyncMutex<()>,
    pub(super) store: Store,
    pub(super) adapters: Arc<Adapters>,
    pub(super) warm: Arc<WarmChats>,
    pub(super) scheduler: Arc<Notify>,
}

impl AgentCli {
    pub fn new(
        config: AgentCliConfig,
        store: Store,
        adapters: Arc<Adapters>,
        warm: Arc<WarmChats>,
        scheduler: Arc<Notify>,
    ) -> Arc<Self> {
        Arc::new(Self {
            config,
            cache: ProbeCache::default(),
            latest: LatestVersions::default(),
            updates: Updates::default(),
            admission: AsyncMutex::new(()),
            store,
            adapters,
            warm,
            scheduler,
        })
    }

    pub async fn list(&self, force: bool) -> Result<Vec<AgentCliView>, OpError> {
        let checked_at = self.store.read(|conn| now(conn)).await?;
        let views = self
            .cache
            .views(Instant::now(), force, |spec| {
                let enabled = self.adapters.get(spec.harness).is_some();

                probe_agent(spec, &self.config, enabled, checked_at.clone())
            })
            .await;

        Ok(views
            .into_iter()
            .map(|view| AgentCliView {
                update: self.updates.view(view.harness),
                ..view
            })
            .collect())
    }

    pub fn invalidate(&self, harness: Harness) {
        self.cache.invalidate(harness);
    }
}

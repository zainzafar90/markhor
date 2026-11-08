use std::time::Instant;

use markhor_contract::agent_cli::AgentCliView;
use markhor_contract::agent_version::AgentVersion;

use crate::agent_cli::latest::package_of;
use crate::agent_cli::latest_fetch::fetch_latest;
use crate::agent_cli::state::AgentCli;
use crate::agent_cli::update_brew::homebrew_keg;
use crate::op_error::OpError;

impl AgentCli {
    /* agents page only: open or Refresh */
    pub async fn list_with_latest(&self, force: bool) -> Result<Vec<AgentCliView>, OpError> {
        let views = self.list(force).await?;

        if force {
            self.latest.clear();
        }

        Ok(futures::future::join_all(views.into_iter().map(|view| self.with_latest(view))).await)
    }

    async fn with_latest(&self, view: AgentCliView) -> AgentCliView {
        let Some(registry) = self.config.registry.as_deref() else {
            return view;
        };
        let current = view.version.as_deref().and_then(AgentVersion::find);
        let (Some(package), Some(current), Some(binary)) = (
            package_of(view.harness),
            current,
            view.binary_path.as_deref(),
        ) else {
            return view;
        };

        /* brew lags the registry; skip lookup */
        if brew_owned(binary).await {
            return view;
        }

        let latest = self
            .latest
            .cached(package, Instant::now(), || fetch_latest(registry, package))
            .await;

        match latest {
            Some(latest) => AgentCliView {
                latest_version: Some(latest.to_string()),
                update_available: Some(latest > current),
                ..view
            },
            None => view,
        }
    }
}

async fn brew_owned(binary: &str) -> bool {
    match tokio::fs::canonicalize(binary).await {
        Ok(real) => homebrew_keg(&real.to_string_lossy()).is_some(),
        Err(error) => {
            tracing::debug!(%error, "install path not resolved for the keg check");

            false
        }
    }
}

use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_contract::acp_agent::AcpAgentInfo;
use tokio::sync::watch;

use crate::acp::config::load_agents;
use crate::adapter_select::Adapters;

/* Ok(true): the agent list changed and is live */
pub fn reload_once(adapters: &Adapters, data_dir: &Path) -> Result<bool, String> {
    let specs = load_agents(data_dir)?;

    if adapters.acp_specs() == specs {
        return Ok(false);
    }

    adapters.reload_acp(specs)?;

    Ok(true)
}

/* the list reads the file, so edits show without a timer */
pub async fn list_acp_agents(adapters: &Arc<Adapters>, data_dir: &Path) -> Vec<AcpAgentInfo> {
    log_reload(reload_in_background(adapters, data_dir).await);

    adapters.acp_agents()
}

pub async fn watch_acp_agents(
    adapters: Arc<Adapters>,
    data_dir: PathBuf,
    mut shutdown: watch::Receiver<bool>,
) {
    loop {
        tokio::select! {
            () = adapters.acp_changed() => {}
            _ = shutdown.changed() => return,
        }

        log_reload(reload_in_background(&adapters, &data_dir).await);
    }
}

fn log_reload(outcome: Result<bool, String>) {
    match outcome {
        Ok(true) => tracing::info!("reloaded the ACP agent list"),
        Ok(false) => {}
        Err(error) => {
            tracing::error!(%error, "ACP agent list not reloaded; keeping the current one");
        }
    }
}

async fn reload_in_background(adapters: &Arc<Adapters>, data_dir: &Path) -> Result<bool, String> {
    let (adapters, data_dir) = (adapters.clone(), data_dir.to_path_buf());

    tokio::task::spawn_blocking(move || reload_once(&adapters, &data_dir))
        .await
        .unwrap_or_else(|error| Err(format!("reload task failed: {error}")))
}

#[cfg(test)]
#[path = "acp-reload-tests.rs"]
mod tests;

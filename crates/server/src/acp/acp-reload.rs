use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_acp::AcpAgentSpec;
use tokio::sync::watch;

use crate::acp::config::load_agents;
use crate::adapter_select::Adapters;

const POLL_EVERY: Duration = Duration::from_secs(5);

/* Ok(true): the agent list changed and is live */
pub fn reload_once(
    adapters: &Adapters,
    data_dir: &Path,
    last: &mut Option<Vec<AcpAgentSpec>>,
) -> Result<bool, String> {
    let specs = load_agents(data_dir)?;

    if last.as_ref() == Some(&specs) {
        return Ok(false);
    }

    adapters.reload_acp(specs.clone())?;
    *last = Some(specs);

    Ok(true)
}

pub async fn watch_acp_agents(
    adapters: Arc<Adapters>,
    data_dir: PathBuf,
    shutdown: watch::Receiver<bool>,
) {
    watch_every(adapters, data_dir, shutdown, POLL_EVERY).await;
}

async fn watch_every(
    adapters: Arc<Adapters>,
    data_dir: PathBuf,
    mut shutdown: watch::Receiver<bool>,
    every: Duration,
) {
    let mut last = None;
    let mut last_problem = String::new();

    loop {
        let (checked, outcome) = reload_in_background(&adapters, &data_dir, last).await;

        last = checked;

        match outcome {
            Ok(true) => tracing::info!("reloaded the ACP agent list"),
            Ok(false) => last_problem.clear(),
            Err(error) if error != last_problem => {
                tracing::error!(%error, "ACP agent list not reloaded; keeping the current one");
                last_problem = error;
            }
            Err(_) => {}
        }

        /* no agents: nothing to poll for */
        let idle = adapters.acp_agents().is_empty();
        let tick = async {
            match idle {
                true => std::future::pending().await,
                false => tokio::time::sleep(every).await,
            }
        };

        tokio::select! {
            () = tick => {}
            () = adapters.acp_changed() => {}
            _ = shutdown.changed() => return,
        }
    }
}

type Reloaded = (Option<Vec<AcpAgentSpec>>, Result<bool, String>);

async fn reload_in_background(
    adapters: &Arc<Adapters>,
    data_dir: &Path,
    mut last: Option<Vec<AcpAgentSpec>>,
) -> Reloaded {
    let (adapters, data_dir) = (adapters.clone(), data_dir.to_path_buf());
    let work = tokio::task::spawn_blocking(move || {
        let outcome = reload_once(&adapters, &data_dir, &mut last);

        (last, outcome)
    })
    .await;

    work.unwrap_or_else(|error| (None, Err(format!("reload task failed: {error}"))))
}

#[cfg(test)]
#[path = "acp-reload-tests.rs"]
mod tests;

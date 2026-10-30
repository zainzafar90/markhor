use std::time::Duration;

use markhor_contract::harness::Harness;

use crate::agent_cli::spec::MANAGED;
use crate::agent_cli::state::AgentCli;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::process::shared::{shared_groups, update_key};
use crate::process::stop::end_group;
use crate::run::boot::BootRecovery;
use crate::store::handle::Store;

const POLL: Duration = Duration::from_millis(50);

impl AgentCli {
    /* shutdown: no updater outlives the server */
    pub async fn stop_updates(&self) {
        for group in self.updates.running_groups() {
            if let Err(error) = end_group(Some(group)).await {
                tracing::error!(group, %error, "updater group not ended; boot will sweep it");
            }
        }

        while !self.updates.running_groups().is_empty() {
            tokio::time::sleep(POLL).await;
        }
    }

    /* boot: what the sweep stopped reads as unknown */
    pub async fn note_cut(&self, boot: &BootRecovery) -> Result<(), OpError> {
        let (cut, unconfirmed) = (&boot.interrupted_updates, &boot.unconfirmed_updates);

        if cut.is_empty() {
            return Ok(());
        }

        let at = self.store.read(|conn| now(conn)).await?;

        for harness in cut {
            match unconfirmed.contains(harness) {
                true => self.updates.unconfirmed(*harness, at.clone()),
                false => self.updates.interrupted(*harness, at.clone()),
            }
        }

        Ok(())
    }
}

/* updaters a crash left; read before the boot sweep clears them */
pub async fn interrupted_updates(store: &Store) -> Result<Vec<Harness>, OpError> {
    let rows = store.read(|conn| shared_groups(conn)).await?;

    Ok(MANAGED
        .iter()
        .filter(|spec| {
            rows.iter()
                .any(|(key, _, _)| *key == update_key(spec.harness))
        })
        .map(|spec| spec.harness)
        .collect())
}

#[cfg(test)]
#[path = "agent-cli-update-stop-tests.rs"]
mod tests;

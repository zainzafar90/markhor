use std::time::Duration;

use markhor_contract::harness::Harness;

use crate::agent_cli::spec::MANAGED;
use crate::agent_cli::state::AgentCli;
use crate::agent_cli::update_saved::save_update;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::process::owned::{Owner, owned_processes};
use crate::process::shared::update_key;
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
                false => {
                    self.updates.interrupted(*harness, at.clone());
                    self.save_cut(*harness).await?;
                }
            }
        }

        Ok(())
    }
}

impl AgentCli {
    /* the cut update replaces the older saved result */
    async fn save_cut(&self, harness: Harness) -> Result<(), OpError> {
        let Some(view) = self.updates.view(harness) else {
            return Ok(());
        };

        self.store
            .write(move |tx| save_update(tx, harness, "interrupted", &view))
            .await
    }
}

/* crash-left updaters; read before boot sweep clears them */
pub async fn interrupted_updates(store: &Store) -> Result<Vec<Harness>, OpError> {
    let rows = store.read(|conn| owned_processes(conn)).await?;

    Ok(MANAGED
        .iter()
        .filter(|spec| {
            rows.iter()
                .any(|row| row.owner == Owner::Shared(update_key(spec.harness)))
        })
        .map(|spec| spec.harness)
        .collect())
}

#[cfg(test)]
#[path = "agent-cli-update-stop-tests.rs"]
mod tests;

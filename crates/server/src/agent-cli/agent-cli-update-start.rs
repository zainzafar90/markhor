use std::path::{Path, PathBuf};
use std::sync::Arc;

use zenro_contract::agent_cli::AgentUpdateView;
use zenro_contract::harness::Harness;
use zenro_contract::reply::ErrorCode;

use crate::agent_cli::busy::{busy_message, chats_running};
use crate::agent_cli::find::{Located, locate};
use crate::agent_cli::probe::read_version;
use crate::agent_cli::spec::{CliSpec, spec_of};
use crate::agent_cli::state::AgentCli;
use crate::agent_cli::update_run::{UpdateJob, spawn_update};
use crate::agent_cli::update_state::Begin;
use crate::journal::append::now;
use crate::op_error::OpError;

/* replayed: this agent's update was already running */
pub struct Started {
    pub update: AgentUpdateView,
    pub replayed: bool,
}

impl AgentCli {
    pub async fn start_update(self: &Arc<Self>, harness: Harness) -> Result<Started, OpError> {
        let spec =
            spec_of(harness).ok_or_else(|| OpError::invalid("Zenro does not update that agent"))?;
        let binary = installed_binary(spec, self)?;
        let from = version_before(spec, self, &binary).await;
        let started_at = self.store.read(|conn| now(conn)).await?;

        /* held before the check, so no run can slip in between */
        let (run, previous) = match self.updates.begin(harness, from.clone(), started_at) {
            Begin::Already(live) => {
                return Ok(Started {
                    update: live.view(),
                    replayed: true,
                });
            }
            Begin::Started { run, previous } => (run, previous),
        };

        if let Err(error) = self.refuse_if_running(spec).await {
            self.updates.cancel(harness, previous);

            return Err(error);
        }

        self.warm.release_harness(harness).await;
        spawn_update(UpdateJob {
            agent_cli: self.clone(),
            shared: run.clone(),
            spec,
            binary,
            from,
        });

        Ok(Started {
            update: run.view(),
            replayed: false,
        })
    }

    async fn refuse_if_running(&self, spec: &CliSpec) -> Result<(), OpError> {
        let harness = spec.harness;
        let chats = self
            .store
            .read(move |conn| chats_running(conn, harness))
            .await?;

        match chats {
            0 => Ok(()),
            _ => Err(OpError::rejected(
                ErrorCode::RunActive,
                busy_message(spec.name, chats),
            )),
        }
    }
}

/* an unreadable version may be what the update fixes */
async fn version_before(spec: &CliSpec, agent_cli: &AgentCli, binary: &Path) -> Option<String> {
    match read_version(spec, &agent_cli.config, binary).await {
        Ok(version) => Some(version.to_string()),
        Err(why) => {
            tracing::warn!(harness = spec.binary, %why, "version before update unknown");

            None
        }
    }
}

/* the updater runs the CLI the adapter would run, never a guess */
fn installed_binary(spec: &CliSpec, agent_cli: &AgentCli) -> Result<PathBuf, OpError> {
    match locate(spec, &agent_cli.config) {
        Located::OnPath(binary) => Ok(binary),
        Located::OffPath(found) => Err(OpError::rejected(
            ErrorCode::NotFound,
            format!(
                "{} is at {}, but not on the server's PATH.",
                spec.name,
                found.display()
            ),
        )),
        Located::Missing => Err(OpError::rejected(
            ErrorCode::NotFound,
            format!("{} is not installed on this machine.", spec.name),
        )),
    }
}

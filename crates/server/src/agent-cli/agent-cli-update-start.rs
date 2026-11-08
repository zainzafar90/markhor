use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_contract::agent_cli::AgentUpdateView;
use markhor_contract::harness::Harness;
use markhor_contract::reply::ErrorCode;

use crate::agent_cli::busy::{busy_message, chats_running};
use crate::agent_cli::find::{Located, locate_blocking, on_path};
use crate::agent_cli::probe::read_version;
use crate::agent_cli::spec::{CliSpec, spec_of};
use crate::agent_cli::state::AgentCli;
use crate::agent_cli::update_plan::{UpdatePlan, plan_installed};
use crate::agent_cli::update_run::{UpdateCommand, UpdateJob, spawn_update};
use crate::agent_cli::update_state::Begin;
use crate::journal::append::now;
use crate::op_error::OpError;

pub struct Started {
    pub update: AgentUpdateView,
    pub replayed: bool,
}

impl AgentCli {
    pub async fn start_update(self: &Arc<Self>, harness: Harness) -> Result<Started, OpError> {
        let spec = spec_of(harness)
            .ok_or_else(|| OpError::invalid("Markhor does not update that agent"))?;
        let binary = installed_binary(spec, self).await?;
        let command = update_command(spec, self, &binary).await?;
        let from = version_before(spec, self, &binary).await;
        let started_at = self.store.read(|conn| now(conn)).await?;

        /* hold first, then check for runs; claims wait */
        let turn = self.admission_turn().await;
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

        drop(turn);
        self.warm.release_harness(harness).await;
        spawn_update(UpdateJob {
            agent_cli: self.clone(),
            shared: run.clone(),
            spec,
            binary,
            command,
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

async fn update_command(
    spec: &CliSpec,
    agent_cli: &AgentCli,
    binary: &Path,
) -> Result<UpdateCommand, OpError> {
    match plan_installed(spec, binary).await {
        UpdatePlan::Native { env } => Ok(UpdateCommand {
            program: binary.to_path_buf(),
            args: spec
                .update_args
                .iter()
                .map(|arg| (*arg).to_owned())
                .collect(),
            env,
        }),
        UpdatePlan::Package { program, args } => {
            let found = on_path(Path::new(program), agent_cli.config.path.as_deref());

            Ok(UpdateCommand {
                program: found.ok_or_else(|| {
                    OpError::rejected(
                        ErrorCode::NotFound,
                        format!("{program} is not on the server's PATH."),
                    )
                })?,
                args,
                env: Vec::new(),
            })
        }
        UpdatePlan::Brew { brew, args } => Ok(UpdateCommand {
            program: brew,
            args,
            env: Vec::new(),
        }),
        UpdatePlan::Manual => Err(OpError::rejected(
            ErrorCode::Unsupported,
            format!(
                "{} was not installed by its standalone installer or a package manager Markhor knows. Update it the way you installed it.",
                spec.name
            ),
        )),
    }
}

async fn version_before(spec: &CliSpec, agent_cli: &AgentCli, binary: &Path) -> Option<String> {
    match read_version(spec, &agent_cli.config, binary).await {
        Ok(version) => Some(version.to_string()),
        Err(why) => {
            tracing::warn!(harness = spec.binary, %why, "version before update unknown");

            None
        }
    }
}

async fn installed_binary(spec: &CliSpec, agent_cli: &AgentCli) -> Result<PathBuf, OpError> {
    let located = locate_blocking(spec, &agent_cli.config)
        .await
        .map_err(OpError::Persistence)?;

    match located {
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

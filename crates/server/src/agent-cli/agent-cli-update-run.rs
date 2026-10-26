use std::path::PathBuf;
use std::sync::Arc;

use zenro_contract::agent_cli::UpdateOutcome;

use crate::agent_cli::probe::read_version;
use crate::agent_cli::run::run_streaming;
use crate::agent_cli::spec::CliSpec;
use crate::agent_cli::state::AgentCli;
use crate::agent_cli::update_outcome::{Finish, decide, needs_reprobe};
use crate::agent_cli::update_state::Shared;
use crate::journal::append::now;

pub struct UpdateJob {
    pub agent_cli: Arc<AgentCli>,
    pub shared: Arc<Shared>,
    pub spec: &'static CliSpec,
    pub binary: PathBuf,
    pub from: Option<String>,
}

/* the fixed updater line, output streamed to the record as it comes */
async fn run_update(job: &UpdateJob) {
    let config = &job.agent_cli.config;
    let ran = run_streaming(
        &job.binary,
        job.spec.update_args,
        config.update_limit,
        |chunk| job.shared.push(chunk),
    )
    .await;
    let after = match needs_reprobe(&ran) {
        true => Some(
            read_version(job.spec, config, &job.binary)
                .await
                .map(|version| version.to_string()),
        ),
        false => None,
    };
    let done = decide(ran, job.from.as_deref(), after, job.shared.tail_last_line());
    let ended_at = match job.agent_cli.store.read(|conn| now(conn)).await {
        Ok(at) => Some(at),
        Err(error) => {
            tracing::error!(%error, "update end time not read");

            None
        }
    };

    tracing::info!(harness = job.spec.binary, outcome = ?done.outcome, "agent update ended");
    job.shared.finish(done, ended_at);
    job.agent_cli.invalidate(job.spec.harness);
    job.agent_cli.scheduler.notify_one();
}

/* a dead task must not hold the agent's queue for ever */
pub fn spawn_update(job: UpdateJob) {
    tokio::spawn(async move {
        let job = Arc::new(job);
        let inner = job.clone();

        if let Err(error) = tokio::spawn(async move { run_update(&inner).await }).await {
            tracing::error!(%error, harness = job.spec.binary, "update task died");
            job.shared.finish(
                Finish {
                    outcome: UpdateOutcome::Unknown,
                    to_version: None,
                    exit_code: None,
                    last_line: Some("The update stopped early; Refresh to check.".to_owned()),
                },
                None,
            );
            job.agent_cli.scheduler.notify_one();
        }
    });
}

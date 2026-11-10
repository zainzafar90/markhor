use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_contract::agent_cli::UpdateOutcome;

use crate::agent_cli::probe::read_version;
use crate::agent_cli::run::run_streaming;
use crate::agent_cli::spec::CliSpec;
use crate::agent_cli::state::AgentCli;
use crate::agent_cli::update_outcome::{Finish, decide, needs_reprobe};
use crate::agent_cli::update_saved::save_update;
use crate::agent_cli::update_state::Shared;
use crate::journal::append::now;
use crate::process::marker::read_start_marker_async;
use crate::process::owned::forget_owned;
use crate::process::shared::{record_shared, update_key};

/* fixed argv, no shell, folder variables only */
pub struct UpdateCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(&'static str, PathBuf)>,
}

pub struct UpdateJob {
    pub agent_cli: Arc<AgentCli>,
    pub shared: Arc<Shared>,
    pub spec: &'static CliSpec,
    pub binary: PathBuf,
    pub command: UpdateCommand,
    pub from: Option<String>,
}

async fn run_update(job: &UpdateJob) {
    let config = &job.agent_cli.config;
    let command = &job.command;
    let args: Vec<&str> = command.args.iter().map(String::as_str).collect();
    let env: Vec<(&str, &Path)> = command
        .env
        .iter()
        .map(|(key, dir)| (*key, dir.as_path()))
        .collect();
    let ran = run_streaming(
        &command.program,
        &args,
        &env,
        config.update_limit,
        true,
        async |group| own_group(job, group).await,
        |stream, chunk| job.shared.push(stream, chunk),
    )
    .await;

    forget_group(job).await;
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
    save_result(job).await;
    job.agent_cli.invalidate(job.spec.harness);
    job.agent_cli.scheduler.notify_one();
}

async fn save_result(job: &UpdateJob) {
    let view = job.shared.view();
    let harness = job.spec.harness;
    let method = method_of(&job.command.program);
    let saved = job
        .agent_cli
        .store
        .write(move |tx| save_update(tx, harness, &method, &view))
        .await;

    if let Err(error) = saved {
        tracing::error!(%error, harness = job.spec.binary, "update result not saved");
    }
}

/* program that ran: agent, npm or brew */
fn method_of(program: &Path) -> String {
    program
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/* a crash leaves this row for boot sweep */
async fn own_group(job: &UpdateJob, group: u32) -> Result<(), String> {
    let marker = read_start_marker_async(group)
        .await
        .map_err(|error| format!("cannot read the updater's start time: {error}"))?;

    /* already gone: nothing to own */
    let Some(marker) = marker else {
        return Ok(());
    };
    let (key, recorded) = (update_key(job.spec.harness), marker.clone());

    job.agent_cli
        .store
        .write(move |tx| record_shared(tx, &key, group, &recorded))
        .await
        .map_err(|error| format!("cannot record the updater: {error}"))?;
    job.shared.own(group, marker);

    Ok(())
}

async fn forget_group(job: &UpdateJob) {
    let Some((group, marker)) = job.shared.owned() else {
        return;
    };
    let forgotten = job
        .agent_cli
        .store
        .write(move |tx| forget_owned(tx, group, &marker))
        .await;

    if let Err(error) = forgotten {
        tracing::error!(%error, group, "updater row kept; boot will clear it");
    }
}

/* a dead task must release the queue */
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
            forget_group(&job).await;
            job.agent_cli.scheduler.notify_one();
        }
    });
}

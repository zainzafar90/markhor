use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, Point};
use markhor_contract::ids::RunId;
use tokio::sync::{Notify, watch};
use tokio::time::Instant;

use crate::account::service::Accounts;
use crate::adapter_select::Adapters;
use crate::agent_cli::state::AgentCli;
use crate::attachment::files::AttachmentDir;
use crate::checkpoint::Checkpoints;
use crate::composer::catalog::CommandCatalog;
use crate::dispatch::active_runs::ActiveRuns;
use crate::dispatch::claim::{claim_command, fail_unidentified, refuse_or_repair};
use crate::dispatch::folder_locks::FolderLocks;
use crate::dispatch::recovering::Recovering;
use crate::dispatch::run::run_claimed;
use crate::dispatch::start_stagger::StartStagger;
use crate::mcp::sessions::McpSessions;
use crate::op_error::OpError;
use crate::project_search::index_store::IndexStore;
use crate::queue::ready::ready_conversations;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

const RETRY_DELAY: Duration = Duration::from_secs(1);

pub struct Dispatcher {
    pub store: Store,
    pub adapters: Arc<Adapters>,
    pub active_runs: Arc<ActiveRuns>,
    pub scheduler: Arc<Notify>,
    pub schedule_wake: Arc<Notify>,
    pub barriers: Arc<Barriers>,
    pub recovering: Arc<Recovering>,
    pub folder_locks: Arc<FolderLocks>,
    pub warm: Arc<WarmChats>,
    pub agent_cli: Arc<AgentCli>,
    pub accounts: Arc<Accounts>,
    pub attachments: AttachmentDir,
    pub checkpoints: Checkpoints,
    pub mcp: McpSessions,
    pub search_index: IndexStore,
    pub commands: Arc<CommandCatalog>,
}

/* the claim enforces one run per conversation */
pub async fn run_scheduler(ctx: Arc<Dispatcher>, mut shutdown: watch::Receiver<bool>) {
    let mut starts = StartStagger::default();

    loop {
        if *shutdown.borrow() {
            return;
        }

        let next = match dispatch_ready(&ctx, &mut starts).await {
            Ok(next) => next,
            Err(error) => {
                tracing::error!(%error, "dispatch pass failed; retrying");
                Some(Instant::now() + RETRY_DELAY)
            }
        };
        let wake = next.unwrap_or_else(Instant::now);

        tokio::select! {
            () = ctx.scheduler.notified() => {}
            _ = shutdown.changed() => return,
            () = tokio::time::sleep_until(wake), if next.is_some() => {}
        }
    }
}

async fn dispatch_ready(
    ctx: &Arc<Dispatcher>,
    starts: &mut StartStagger,
) -> Result<Option<Instant>, OpError> {
    let ready = ctx.store.read(|conn| ready_conversations(conn)).await?;
    if ready.is_empty() {
        return Ok(None);
    }

    ctx.barriers.reach(Point::BeforeClaim).await;

    let mut next: Option<Instant> = None;

    for chat in ready {
        let (conversation_id, folder) = (chat.id, chat.folder);

        if ctx.recovering.holds(conversation_id) {
            continue;
        }

        let now = Instant::now();
        let due = starts.due(chat.group.as_deref(), now);

        if due > now {
            next = Some(next.map_or(due, |next| next.min(due)));

            continue;
        }

        ctx.barriers.reach(Point::BeforeClaimAdmission).await;

        let turn = ctx.agent_cli.admission_turn().await;

        let run_id = RunId::new_v7();
        let Some(interrupt) = ctx.active_runs.register(run_id) else {
            /* an update is installing; its failure wakes us */
            continue;
        };
        let claim = claim_command(ctx, conversation_id, run_id, Some(folder.clone()));
        let claimed = match ctx.folder_locks.claim_unless_held(&folder, claim).await {
            Ok(Some(claimed)) => claimed,
            Ok(None) => {
                /* git action holds folder; its release wakes us */
                ctx.active_runs.remove(run_id);

                continue;
            }
            Err(error) => {
                fail_unidentified(ctx, conversation_id, run_id, error).await?;

                continue;
            }
        };

        drop(turn);
        ctx.barriers.reach(Point::AfterClaimAdmission).await;

        match claimed {
            Ok(Some(claim)) => {
                starts.started(chat.group.as_deref(), Instant::now());

                tracing::info!(
                    %conversation_id,
                    command_id = %claim.command_id,
                    %run_id,
                    refused = claim.refusal.is_some(),
                    "claimed command"
                );

                match claim.refusal {
                    Some(reason) => {
                        tokio::spawn(refuse_or_repair(ctx.clone(), claim, reason, interrupt));
                    }
                    None => {
                        tokio::spawn(run_claimed(ctx.clone(), claim, interrupt));
                    }
                }
            }
            Ok(None) => ctx.active_runs.remove(run_id),
            Err(error) => {
                ctx.active_runs.remove(run_id);

                return Err(error);
            }
        }
    }

    Ok(next)
}

#[cfg(test)]
#[path = "dispatch-scheduler-tests.rs"]
mod tests;

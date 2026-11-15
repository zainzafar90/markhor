use std::sync::Arc;

use markhor_adapter_fake::Point;
use markhor_contract::adapter::TurnRequest;
use markhor_contract::event::RunEndStatus;
use tokio::sync::watch;

use super::finish;
use super::start::{check_turn, note_spawn_attempt, start_turn};
use crate::dispatch::idle_compaction::compacts_first;
use crate::dispatch::outcome::ended;
use crate::dispatch::pump::{Pumped, pump_events};
use crate::dispatch::references::TurnInput;
use crate::dispatch::scheduler::Dispatcher;
use crate::dispatch::signed_out::note_signed_out;
use crate::mcp::attach::turn_spawn;
use crate::mcp::children::queued_breach;
use crate::op_error::OpError;
use crate::process::own::current_identity;
use crate::queue::claim::Claim;
use crate::run::record::RunScope;
use crate::secrets::mask_fields::agent_secrets;
use crate::warm::policy::WarmFingerprint;

pub(super) enum Launch {
    Done,
    /* adapter proved resume target gone; nothing sent */
    ResumeLost,
}

async fn settled(
    ctx: &Arc<Dispatcher>,
    scope: &RunScope,
    outcome: crate::run::record::RunOutcome,
) -> Result<Launch, OpError> {
    finish(ctx, scope, outcome).await.map(|()| Launch::Done)
}

async fn agent_env(
    ctx: &Arc<Dispatcher>,
    conversation: markhor_contract::ids::ConversationId,
    harness: markhor_contract::harness::Harness,
) -> Result<markhor_contract::project_env::ProjectEnv, OpError> {
    use markhor_contract::harness::Harness;

    use crate::secrets::project_env::{approved_count, project_env};

    let folder = ctx
        .store
        .read(move |conn| crate::conversation::folder::chat_folder(conn, conversation))
        .await?;

    match folder.project {
        Some((_, root)) if matches!(harness, Harness::Pi | Harness::Opencode | Harness::Acp) => {
            match approved_count(&root).await? {
                0 => Ok(Default::default()),
                count => Err(OpError::invalid(format!(
                    "this agent cannot receive the {count} approved env variable(s) from markhor.json; use Claude, Codex or Cursor, or revoke the approval"
                ))),
            }
        }
        Some((_, root)) => project_env(&root).await,
        None => Ok(Default::default()),
    }
}

/* dispatch step 2: start, pump, record end */
pub(super) async fn launch(
    ctx: &Arc<Dispatcher>,
    claim: Claim,
    (text, references, images): TurnInput,
    scope: &RunScope,
    interrupt: &watch::Receiver<bool>,
) -> Result<Launch, OpError> {
    let conversation_id = claim.conversation_id;
    let harness = claim.harness;
    let claimed_mode = claim.controls.permission_mode;
    let claim_parent = claim.parent;
    let mut spawn =
        turn_spawn(&ctx.mcp, &ctx.store, conversation_id, claim.run_id, harness).await?;

    spawn.acp_agent = claim.acp_agent.clone();
    spawn.config_dir = claim.config_dir.clone();
    spawn.env = agent_env(ctx, conversation_id, harness).await?;
    spawn.compact_first = compacts_first(
        ctx,
        (conversation_id, claim.command_id),
        harness,
        claim.resume,
        &text,
    )
    .await?;

    let account_dir = claim.config_dir.clone();

    let mut request = TurnRequest {
        run_id: claim.run_id,
        conversation_id,
        cwd: claim.cwd,
        text,
        images,
        model: claim.model,
        native_session_id: claim.native_session_id,
        resume: claim.resume,
        references,
        subagents: claim.subagents,
        controls: claim.controls,
        keep_warm: false,
        cut: claim.cut,
        spawn,
    };
    let fingerprint = WarmFingerprint::of(harness, &request);

    if let Err(outcome) = check_turn(ctx, harness, &request) {
        return settled(ctx, scope, outcome).await;
    }

    let warmth = match ctx
        .warm
        .before_turn(
            conversation_id,
            scope.run_id,
            &fingerprint,
            request.spawn.mcp.as_ref().map(|attach| &attach.token),
        )
        .await
    {
        Ok(warmth) => warmth,
        Err(reason) => {
            return settled(ctx, scope, ended(RunEndStatus::Failed, reason.to_owned())).await;
        }
    };

    request.keep_warm = warmth.keep_warm;

    /* one gate: mode read, agent start; lowering waits */
    let gate = ctx.mcp.launching().await;
    let breach = match claim_parent {
        Some(parent) => {
            ctx.store
                .read(move |conn| queued_breach(conn, parent, conversation_id, claimed_mode))
                .await?
        }
        None => None,
    };

    if let Some(reason) = breach {
        ctx.warm.start_failed(conversation_id, warmth).await;

        return settled(ctx, scope, ended(RunEndStatus::Failed, reason)).await;
    }

    if let Err(outcome) = note_spawn_attempt(ctx, harness, &request).await {
        ctx.warm.start_failed(conversation_id, warmth).await;

        return settled(ctx, scope, outcome).await;
    }

    ctx.barriers.reach(Point::AfterCeilingCheck).await;

    let hidden = agent_secrets(request.spawn.env.hidden());
    let started = start_turn(ctx, harness, request).await;

    drop(gate);

    let (handle, identity) = match started {
        Ok(started) => started,
        Err(outcome) => {
            ctx.agent_cli.invalidate(harness);
            ctx.warm.start_failed(conversation_id, warmth).await;

            return settled(ctx, scope, outcome).await;
        }
    };

    ctx.warm.started(&warmth, &identity).await;

    ctx.active_runs.attach_replies(
        scope.run_id,
        handle.decisions.clone(),
        handle.answers.clone(),
        handle.steers.clone(),
    );

    ctx.active_runs
        .attach_stops(scope.run_id, handle.stops.clone());

    let pumped = pump_events(ctx, scope, handle, interrupt.clone(), &hidden).await;
    let (outcome, parked) = match pumped {
        Ok(Pumped::Ended { outcome, parked }) => (outcome, parked),
        Ok(Pumped::ResumeLost) => return Ok(Launch::ResumeLost),
        Err(error) => {
            ctx.warm.release_unrecorded(conversation_id, harness).await;

            return Err(error);
        }
    };

    note_signed_out(ctx, harness, account_dir.as_deref(), &outcome).await;

    if parked {
        let identity = current_identity(&ctx.store, scope.run_id, identity).await;

        ctx.warm
            .settle(conversation_id, fingerprint, identity, &outcome)
            .await;
    }

    settled(ctx, scope, outcome).await
}

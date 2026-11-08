use futures::StreamExt;
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{RemoveOutcome, Worktree, WorktreeState};
use markhor_contract::worktree_cleanup::{
    CleanupKept, CleanupReason, CleanupRemoved, CleanupReport, CleanupSkipped,
};

use crate::op_error::OpError;
use crate::worktree::config::{Rules as Settings, load_rules};
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::guards::{Rules, keep_reasons};
use crate::worktree::held::held_for_recovery;
use crate::worktree::merged::is_merged;
use crate::worktree::remove::remove_worktree;
use crate::worktree::row::change_state;
use crate::worktree::stale::{idle_enough, idle_for};
use crate::worktree::status::GIT_PARALLEL;

/* dry_run reads; removal obeys the rules */
pub async fn apply_rules(
    ctx: &WorktreeCtx,
    records: Vec<Worktree>,
    dry_run: bool,
) -> Result<CleanupReport, OpError> {
    let settings = ctx.store.read(|conn| load_rules(conn)).await?;
    let decided: Vec<(Worktree, Result<Option<CleanupReason>, OpError>)> =
        futures::stream::iter(records)
            .map(|record| {
                let settings = &settings;

                async move {
                    let reason = reason_for(ctx, &record, settings).await;

                    (record, reason)
                }
            })
            .buffered(GIT_PARALLEL)
            .collect()
            .await;
    let mut report = CleanupReport {
        environment_id: ctx.store.meta().environment_id,
        dry_run,
        removed: Vec::new(),
        kept: Vec::new(),
        skipped: Vec::new(),
    };

    for (record, reason) in decided {
        let reason = match reason {
            Ok(reason) => reason,
            Err(error) => {
                tracing::warn!(worktree_id = %record.worktree_id, %error, "could not inspect worktree");
                report.skipped.push(CleanupSkipped {
                    worktree_id: record.worktree_id,
                    reason: skip_reason(&error),
                });

                continue;
            }
        };

        if record.state == WorktreeState::Active && reason == Some(CleanupReason::Merged) {
            mark_merged(ctx, record, dry_run).await;

            continue;
        }

        let Some(reason) = reason else {
            continue;
        };

        if reason == CleanupReason::Merged && !settings.after_merge {
            continue;
        }

        settle(ctx, record, reason, dry_run, &mut report).await;
    }

    Ok(report)
}

pub(super) fn skip_reason(error: &OpError) -> String {
    match error.code() {
        ErrorCode::GitBusy => "Worktree is busy; nothing was removed".into(),
        ErrorCode::NotFound => "Worktree no longer exists".into(),
        code => format!("Could not inspect or remove this worktree ({code:?})"),
    }
}

/* idle only for settled chats */
pub(super) async fn reason_for(
    ctx: &WorktreeCtx,
    record: &Worktree,
    settings: &Settings,
) -> Result<Option<CleanupReason>, OpError> {
    if is_merged(record).await? {
        return Ok(Some(CleanupReason::Merged));
    }

    let Some(days) = settings.idle_days else {
        return Ok(None);
    };

    if record.state == WorktreeState::Active {
        return Ok(None);
    }

    if !idle_enough(idle_for(record).await, days) {
        return Ok(None);
    }

    let owner = record.conversation_id;
    let held = ctx
        .store
        .read(move |conn| held_for_recovery(conn, owner))
        .await?;

    Ok((!held).then_some(CleanupReason::Idle))
}

async fn settle(
    ctx: &WorktreeCtx,
    record: Worktree,
    reason: CleanupReason,
    dry_run: bool,
    report: &mut CleanupReport,
) {
    let rules = match reason {
        CleanupReason::Merged => Rules::Automatic,
        CleanupReason::Idle => Rules::Idle,
    };
    let outcome = match dry_run {
        true => keep_reasons(ctx, &record, rules)
            .await
            .map(|reasons| match reasons.is_empty() {
                true => RemoveOutcome::Removed,
                false => RemoveOutcome::Kept { reasons },
            }),
        false => remove_worktree(ctx, record.worktree_id, rules)
            .await
            .map(|done| done.outcome),
    };

    match outcome {
        Ok(RemoveOutcome::Removed) => report.removed.push(CleanupRemoved {
            worktree_id: record.worktree_id,
            branch: record.branch.clone(),
            path: record.path.clone(),
            reason,
            size_bytes: ctx.sizes.lookup(&record.path).map(|(bytes, _)| bytes),
        }),
        Ok(RemoveOutcome::Kept { reasons }) => report.kept.push(CleanupKept {
            worktree_id: record.worktree_id,
            branch: record.branch,
            reasons,
        }),
        Err(error) if error.code() == ErrorCode::GitBusy => {
            tracing::debug!(worktree_id = %record.worktree_id, "worktree busy; next pass retries");
        }
        Err(error) => {
            tracing::warn!(worktree_id = %record.worktree_id, %error, "worktree cleanup failed");
        }
    }
}

async fn mark_merged(ctx: &WorktreeCtx, record: Worktree, dry_run: bool) {
    if dry_run {
        return;
    }

    let meta = ctx.store.meta();
    let worktree_id = record.worktree_id;
    let marked = ctx
        .store
        .write(move |tx| change_state(tx, meta, &record, WorktreeState::Merged))
        .await;

    if let Err(error) = marked {
        tracing::warn!(%worktree_id, %error, "could not mark the worktree merged");
    }
}

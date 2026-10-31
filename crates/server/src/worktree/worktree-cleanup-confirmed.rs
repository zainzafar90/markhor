use std::collections::HashSet;
use std::time::Duration;

use markhor_contract::ids::{ProjectId, WorktreeId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{KeepReason, RemoveOutcome, Worktree, WorktreeState};
use markhor_contract::worktree_cleanup::{
    CleanupKept, CleanupReason, CleanupRemoved, CleanupReport, CleanupSkipped,
};

use crate::op_error::OpError;
use crate::worktree::cleanup::reason_for;
use crate::worktree::config::load_rules;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::guards::{Rules, keep_reasons};
use crate::worktree::remove::{find_for_removal, remove_locked};

pub(super) async fn run_confirmed(
    ctx: &WorktreeCtx,
    ids: Vec<WorktreeId>,
    project: Option<ProjectId>,
    dry_run: bool,
) -> Result<CleanupReport, OpError> {
    let mut report = CleanupReport {
        environment_id: ctx.store.meta().environment_id,
        dry_run,
        removed: Vec::new(),
        kept: Vec::new(),
        skipped: Vec::new(),
    };

    let mut seen = HashSet::new();

    for id in ids {
        if !seen.insert(id) {
            continue;
        }

        let decision = inspect_confirmed(ctx, id, project, dry_run).await;

        match decision {
            Ok(Decision::Removed(record, reason)) => report.removed.push(CleanupRemoved {
                worktree_id: id,
                branch: record.branch,
                size_bytes: ctx.sizes.lookup(&record.path).map(|(bytes, _)| bytes),
                path: record.path,
                reason,
            }),
            Ok(Decision::Kept(record, reasons)) => report.kept.push(CleanupKept {
                worktree_id: id,
                branch: record.branch,
                reasons,
            }),
            Ok(Decision::Skipped(reason)) => report.skipped.push(CleanupSkipped {
                worktree_id: id,
                reason: reason.into(),
            }),
            Err(error) => report.skipped.push(CleanupSkipped {
                worktree_id: id,
                reason: match error.code() {
                    ErrorCode::GitBusy => "Worktree is busy; nothing was removed".into(),
                    ErrorCode::NotFound => "Worktree no longer exists".into(),
                    code => format!("Could not inspect or remove this worktree ({code:?})"),
                },
            }),
        }
    }

    Ok(report)
}

enum Decision {
    Removed(Worktree, CleanupReason),
    Kept(Worktree, Vec<KeepReason>),
    Skipped(&'static str),
}

async fn inspect_confirmed(
    ctx: &WorktreeCtx,
    id: WorktreeId,
    project: Option<ProjectId>,
    dry_run: bool,
) -> Result<Decision, OpError> {
    let found = find_for_removal(ctx, id).await?;

    let _folder = ctx
        .folders
        .acquire_or_busy(&found.worktree.path, Duration::ZERO)
        .await?;

    let record = find_for_removal(ctx, id).await?.worktree;

    if project.is_some_and(|project| project != record.project_id) {
        return Ok(Decision::Skipped(
            "Worktree is outside the confirmed project",
        ));
    }

    if record.state == WorktreeState::Removed {
        return Ok(Decision::Skipped("Worktree was already removed"));
    }

    let settings = ctx.store.read(|conn| load_rules(conn)).await?;

    let Some(reason) = reason_for(&record, &settings).await? else {
        return Ok(Decision::Skipped(
            "Worktree no longer qualifies for cleanup",
        ));
    };

    if record.state == WorktreeState::Active {
        return Ok(Decision::Skipped("Worktree has an open chat"));
    }

    if reason == CleanupReason::Merged && !settings.after_merge {
        return Ok(Decision::Skipped("Cleanup after merge is disabled"));
    }

    let rules = match reason {
        CleanupReason::Merged => Rules::Automatic,
        CleanupReason::Idle => Rules::Idle,
    };

    let outcome = if dry_run {
        let reasons = keep_reasons(ctx, &record, rules).await?;

        if reasons.is_empty() {
            RemoveOutcome::Removed
        } else {
            RemoveOutcome::Kept { reasons }
        }
    } else {
        remove_locked(ctx, id, rules).await?.outcome
    };

    Ok(match outcome {
        RemoveOutcome::Removed => Decision::Removed(record, reason),
        RemoveOutcome::Kept { reasons } => Decision::Kept(record, reasons),
    })
}

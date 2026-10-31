use markhor_contract::worktree_cleanup::{CleanupReport, CleanupRequest};

use markhor_contract::worktree::WorktreeKind;

use crate::op_error::OpError;
use crate::worktree::cleanup::apply_rules;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::reconcile::reconcile_at_boot;
use crate::worktree::row::select_worktrees;

/* live folders only; warm sizes for later */
pub async fn run_cleanup(
    ctx: &WorktreeCtx,
    request: CleanupRequest,
) -> Result<CleanupReport, OpError> {
    if let Some(ids) = request.ids {
        return confirmed::run_confirmed(ctx, ids, request.project_id, request.dry_run).await;
    }

    if !request.dry_run {
        reconcile_at_boot(ctx.clone()).await;
    }

    let project = request.project_id;
    let records = ctx
        .store
        .read(move |conn| match project {
            Some(id) => select_worktrees(
                conn,
                "project_id = ?1 AND state <> 'removed'",
                &id.to_string(),
            ),
            None => select_worktrees(conn, "state <> ?1", "removed"),
        })
        .await?;

    for record in records.iter().filter(|r| r.kind == WorktreeKind::Folder) {
        ctx.sizes.request(&record.path);
    }

    apply_rules(ctx, records, request.dry_run).await
}

#[cfg(test)]
#[path = "worktree-cleanup-confirm-tests.rs"]
mod tests;

#[path = "worktree-cleanup-confirmed.rs"]
mod confirmed;

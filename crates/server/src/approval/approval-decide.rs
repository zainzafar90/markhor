use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::adapter::ApprovalDecision;
use zenro_contract::event::ApprovalStatus;
use zenro_contract::ids::ApprovalId;
use zenro_contract::write::{ApprovalReply, Decision};

use crate::approval::expire::expire_undelivered;
use crate::approval::row::{
    ApprovalScope, SCOPE_COLUMNS, into_scope, journal_resolved, read_scope,
};
use crate::approval::status::{decided_status, parse_approval_status, settled_reply, status_text};
use crate::dispatch::active_runs::ActiveRuns;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

enum Resolution {
    Resolved(ApprovalScope, ApprovalStatus),
    Replayed(ApprovalStatus),
}

/* commit first; then tell the adapter */
pub async fn decide_approval(
    store: &Store,
    active_runs: &ActiveRuns,
    approval_id: ApprovalId,
    decision: Decision,
) -> Result<ApprovalReply, OpError> {
    let meta = store.meta();
    let resolution = store
        .write(move |tx| resolve(tx, meta, approval_id, decision))
        .await?;
    let status = match resolution {
        Resolution::Replayed(status) => status,
        Resolution::Resolved(scope, status) => {
            deliver(store, active_runs, scope, status, decision).await?
        }
    };

    Ok(ApprovalReply {
        environment_id: meta.environment_id,
        approval_id,
        status,
    })
}

fn resolve(
    conn: &Connection,
    meta: EnvironmentMeta,
    approval_id: ApprovalId,
    decision: Decision,
) -> Result<Resolution, OpError> {
    let at = now(conn)?;
    let status = decided_status(decision);
    let won = conn
        .query_row(
            &format!(
                "UPDATE approvals SET status = ?2, resolved_at = ?3
                 WHERE approval_id = ?1 AND status = 'pending' RETURNING {SCOPE_COLUMNS}"
            ),
            params![approval_id.to_string(), status_text(status), at],
            read_scope,
        )
        .optional()?;

    if let Some(raw) = won {
        let scope = into_scope(raw)?;

        journal_resolved(conn, meta, &at, &scope, status)?;

        return Ok(Resolution::Resolved(scope, status));
    }

    let stored: Option<String> = conn
        .query_row(
            "SELECT status FROM approvals WHERE approval_id = ?1",
            params![approval_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(stored) = stored else {
        return Err(OpError::not_found("approval not found"));
    };

    settled_reply(parse_approval_status(&stored)?, decision).map(Resolution::Replayed)
}

async fn deliver(
    store: &Store,
    active_runs: &ActiveRuns,
    scope: ApprovalScope,
    status: ApprovalStatus,
    decision: Decision,
) -> Result<ApprovalStatus, OpError> {
    let message = ApprovalDecision {
        native_id: scope.native_id.clone(),
        allow: decision == Decision::Allow,
    };
    let delivered = match active_runs.decisions(scope.run_id) {
        Some(sender) => matches!(
            tokio::time::timeout(DELIVERY_TIMEOUT, sender.send(message)).await,
            Ok(Ok(()))
        ),
        None => false,
    };

    if delivered {
        return Ok(status);
    }

    tracing::warn!(
        approval_id = %scope.approval_id,
        run_id = %scope.run_id,
        "adapter gone before the decision reached it; expiring"
    );

    let meta = store.meta();
    let approval_id = scope.approval_id;

    store
        .write(move |tx| expire_undelivered(tx, meta, approval_id, status))
        .await?;

    Ok(ApprovalStatus::Expired)
}

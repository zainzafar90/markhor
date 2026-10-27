use std::sync::Arc;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use tokio::sync::oneshot;
use zenro_contract::adapter::ApprovalDecision;
use zenro_contract::event::ApprovalStatus;
use zenro_contract::ids::ApprovalId;
use zenro_contract::write::{ApprovalReply, Decision};

use crate::approval::expire::expire_undelivered;
use crate::approval::row::{
    ApprovalScope, SCOPE_COLUMNS, into_scope, journal_resolved, read_scope,
};
use crate::approval::status::{decided_status, parse_approval_status, settled_reply, status_text};
use crate::dispatch::active_run_delivery::{Job, Settlement};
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

/* commit first; the decision queues in commit order, behind earlier steers */
pub async fn decide_approval(
    store: &Store,
    active_runs: &Arc<ActiveRuns>,
    approval_id: ApprovalId,
    decision: Decision,
) -> Result<ApprovalReply, OpError> {
    let meta = store.meta();
    let (ack, acked) = oneshot::channel();
    let settlement = Arc::new(Settlement::default());
    let owned = settlement.clone();
    let runs = active_runs.clone();
    let resolution = store
        .write_then(
            move |tx| resolve(tx, meta, approval_id, decision),
            move |resolution: &Resolution| {
                if let Resolution::Resolved(scope, _) = resolution {
                    let decision = ApprovalDecision {
                        native_id: scope.native_id.clone(),
                        allow: decision == Decision::Allow,
                    };

                    runs.deliver(
                        scope.run_id,
                        Job::Decision {
                            decision,
                            ack,
                            settlement: owned,
                        },
                    );
                }
            },
        )
        .await?;
    let status = match resolution {
        Resolution::Replayed(status) => status,
        Resolution::Resolved(scope, status) => {
            expire_unless_taken(store, scope, status, (acked, settlement)).await?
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

async fn expire_unless_taken(
    store: &Store,
    scope: ApprovalScope,
    status: ApprovalStatus,
    (acked, settlement): (oneshot::Receiver<()>, Arc<Settlement>),
) -> Result<ApprovalStatus, OpError> {
    if matches!(
        tokio::time::timeout(DELIVERY_TIMEOUT, acked).await,
        Ok(Ok(()))
    ) {
        return Ok(status);
    }

    /* the worker holds it: it will be sent, so it is not expired */
    if !settlement.expire() {
        return Ok(status);
    }

    tracing::warn!(
        approval_id = %scope.approval_id,
        run_id = %scope.run_id,
        "the decision did not reach the agent in time; expiring"
    );

    let meta = store.meta();
    let approval_id = scope.approval_id;

    store
        .write(move |tx| expire_undelivered(tx, meta, approval_id, status))
        .await?;

    Ok(ApprovalStatus::Expired)
}

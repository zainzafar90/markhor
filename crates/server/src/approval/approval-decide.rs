use std::sync::Arc;

use markhor_contract::adapter::{ApprovalAnswer, ApprovalDecision};
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::ApprovalId;
use markhor_contract::write::{ApprovalReply, Decision};
use rusqlite::{Connection, OptionalExtension, params};
use tokio::sync::oneshot;

use crate::approval::answer::{committed_status, effective_answer};
use crate::approval::expire::expire_undelivered;
use crate::approval::row::{
    ApprovalScope, SCOPE_COLUMNS, into_scope, journal_resolved, read_scope,
};
use crate::approval::session_grant::grant_state;
use crate::approval::status::{parse_approval_status, settled_reply, status_text};
use crate::dispatch::active_run_delivery::{Acked, Job, Settlement};
use crate::dispatch::active_runs::ActiveRuns;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

enum Resolution {
    Resolved(ApprovalScope, ApprovalAnswer),
    Replayed(ApprovalStatus),
}

/* commit first; decision queues behind earlier steers */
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
                if let Resolution::Resolved(scope, answer) = resolution {
                    let decision = ApprovalDecision {
                        native_id: scope.native_id.clone(),
                        answer: *answer,
                    };

                    runs.deliver(
                        scope.run_id,
                        Job::Decision(Acked {
                            message: decision,
                            ack,
                            settlement: owned,
                        }),
                    );
                }
            },
        )
        .await?;
    let status = match resolution {
        Resolution::Replayed(status) => status,
        Resolution::Resolved(scope, answer) => {
            let status = committed_status(answer);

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
    let can_allow_session: Option<bool> = conn
        .query_row(
            "SELECT can_allow_session FROM approvals WHERE approval_id = ?1",
            params![approval_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(can_allow_session) = can_allow_session else {
        return Err(OpError::not_found("approval not found"));
    };
    let answer = effective_answer(decision, can_allow_session);
    let status = committed_status(answer);
    let won = conn
        .query_row(
            &format!(
                "UPDATE approvals SET status = ?2, resolved_at = ?3, session_grant = ?4
                 WHERE approval_id = ?1 AND status = 'pending' RETURNING {SCOPE_COLUMNS}"
            ),
            params![
                approval_id.to_string(),
                status_text(status),
                at,
                grant_state(answer)
            ],
            read_scope,
        )
        .optional()?;

    if let Some(raw) = won {
        let scope = into_scope(raw)?;

        journal_resolved(conn, meta, &at, &scope, status)?;

        return Ok(Resolution::Resolved(scope, answer));
    }

    let stored: Option<(String, String)> = conn
        .query_row(
            "SELECT status, session_grant FROM approvals WHERE approval_id = ?1",
            params![approval_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((stored, grant)) = stored else {
        return Err(OpError::not_found("approval not found"));
    };

    settled_reply(parse_approval_status(&stored)?, answer, grant != "none")
        .map(Resolution::Replayed)
}

async fn expire_unless_taken(
    store: &Store,
    scope: ApprovalScope,
    status: ApprovalStatus,
    (acked, settlement): (oneshot::Receiver<()>, Arc<Settlement>),
) -> Result<ApprovalStatus, OpError> {
    if settlement.delivered_within(acked).await {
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

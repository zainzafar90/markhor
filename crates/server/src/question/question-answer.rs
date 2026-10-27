use std::sync::Arc;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use tokio::sync::oneshot;
use zenro_contract::adapter::QuestionAnswer;
use zenro_contract::ids::QuestionId;
use zenro_contract::question::{
    AgentQuestion, AnswerItem, QuestionAnswerBody, QuestionReply, QuestionStatus,
};

use crate::dispatch::active_run_delivery::{Job, Settlement};
use crate::dispatch::active_runs::ActiveRuns;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::question::expire::expire_undelivered;
use crate::question::row::{
    QuestionScope, SCOPE_COLUMNS, into_scope, journal_answered, parse_question_status, read_scope,
    status_text,
};
use crate::question::validate::{settled_reply, validated_status};
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

enum Resolution {
    Answered(QuestionScope, QuestionStatus),
    Replayed(QuestionStatus),
}

/* commit first; the answer queues in commit order, behind earlier steers */
pub async fn answer_question(
    store: &Store,
    active_runs: &Arc<ActiveRuns>,
    question_id: QuestionId,
    body: QuestionAnswerBody,
) -> Result<QuestionReply, OpError> {
    let meta = store.meta();
    let (ack, acked) = oneshot::channel();
    let settlement = Arc::new(Settlement::default());
    let owned = settlement.clone();
    let runs = active_runs.clone();
    let resolution = store
        .write_then(
            move |tx| resolve(tx, meta, question_id, &body),
            move |resolution: &Resolution| {
                if let Resolution::Answered(scope, status) = resolution {
                    let answer = QuestionAnswer {
                        native_id: scope.native_id.clone(),
                        answers: scope.answers.clone(),
                        skipped: *status == QuestionStatus::Skipped,
                    };

                    runs.deliver(
                        scope.run_id,
                        Job::Answer {
                            answer,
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
        Resolution::Answered(scope, status) => {
            expire_unless_taken(store, scope, status, (acked, settlement)).await?
        }
    };

    Ok(QuestionReply {
        environment_id: meta.environment_id,
        question_id,
        status,
    })
}

fn resolve(
    conn: &Connection,
    meta: EnvironmentMeta,
    question_id: QuestionId,
    body: &QuestionAnswerBody,
) -> Result<Resolution, OpError> {
    let Some((questions, stored, stored_answers)) = read_question(conn, question_id)? else {
        return Err(OpError::not_found("question not found"));
    };
    let status = validated_status(&questions, body)?;
    let at = now(conn)?;
    let won = conn
        .query_row(
            &format!(
                "UPDATE questions SET status = ?2, answers = ?3, answered_at = ?4
                 WHERE question_id = ?1 AND status = 'pending' RETURNING {SCOPE_COLUMNS}"
            ),
            params![
                question_id.to_string(),
                status_text(status),
                serde_json::to_string(&body.answers)?,
                at
            ],
            read_scope,
        )
        .optional()?;

    if let Some(raw) = won {
        let scope = into_scope(raw)?;

        journal_answered(conn, meta, &at, &scope, status)?;

        return Ok(Resolution::Answered(scope, status));
    }

    settled_reply((stored, &stored_answers), (status, &body.answers)).map(Resolution::Replayed)
}

type StoredQuestion = (Vec<AgentQuestion>, QuestionStatus, Vec<AnswerItem>);

fn read_question(
    conn: &Connection,
    question_id: QuestionId,
) -> Result<Option<StoredQuestion>, OpError> {
    let raw: Option<(String, String, String)> = conn
        .query_row(
            "SELECT questions, status, answers FROM questions WHERE question_id = ?1",
            params![question_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((questions, status, answers)) = raw else {
        return Ok(None);
    };

    Ok(Some((
        serde_json::from_str(&questions)?,
        parse_question_status(&status)?,
        serde_json::from_str(&answers)?,
    )))
}

async fn expire_unless_taken(
    store: &Store,
    scope: QuestionScope,
    status: QuestionStatus,
    (acked, settlement): (oneshot::Receiver<()>, Arc<Settlement>),
) -> Result<QuestionStatus, OpError> {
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
        question_id = %scope.question_id,
        run_id = %scope.run_id,
        "the answer did not reach the agent in time; expiring"
    );

    let meta = store.meta();
    let question_id = scope.question_id;

    store
        .write(move |tx| expire_undelivered(tx, meta, question_id, status))
        .await?;

    Ok(QuestionStatus::Expired)
}

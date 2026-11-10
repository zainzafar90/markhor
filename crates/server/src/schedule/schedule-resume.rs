use std::sync::Arc;

use jiff::Timestamp;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::schedule_task::{ArmedResume, ResumeAtReset, ResumeOffer, ScheduleTaskView};
use markhor_contract::usage_limits::rfc3339_from_unix;
use rusqlite::{Connection, OptionalExtension};

use crate::account::store::stored_account;
use crate::adapter_select::Adapters;
use crate::command::receipt::{parse_harness, parse_uuid};
use crate::op_error::OpError;
use crate::schedule::resume_arm::resume_in;
use crate::schedule::task_row::{TaskRow, open_resume};
use crate::store::handle::Store;
use crate::usage::limits_record::stored_limits;

const OFFER_AT_FRACTION: f64 = 0.95;

pub struct EndedTurn {
    pub run_id: RunId,
    pub seq: i64,
}

pub fn ended_on_limit(
    conn: &Connection,
    chat: ConversationId,
) -> Result<Option<EndedTurn>, OpError> {
    let row: Option<(i64, String, Option<String>)> = conn
        .query_row(
            "SELECT seq, run_id, json_extract(envelope, '$.data.reason') FROM journal
             WHERE conversation_id = ?1 AND type = 'run.ended' ORDER BY seq DESC LIMIT 1",
            [chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((seq, run_id, Some(reason))) = row else {
        return Ok(None);
    };
    let later: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM receipts WHERE conversation_id = ?1 AND seq > ?2)",
        rusqlite::params![chat.to_string(), seq],
        |row| row.get(0),
    )?;

    if reason != "usage_limit" || later {
        return Ok(None);
    }

    Ok(Some(EndedTurn {
        run_id: RunId(parse_uuid(&run_id)?),
        seq,
    }))
}

fn reset_time(conn: &Connection, chat: ConversationId, now: i64) -> Result<Option<i64>, OpError> {
    let (harness, account): (String, Option<String>) = conn
        .query_row(
            "SELECT harness, account_id FROM conversations WHERE conversation_id = ?1",
            [chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| OpError::not_found("chat not found"))?;
    let whose = (parse_harness(&harness)?, stored_account(account)?);
    let Some(limits) = stored_limits(conn, whose)? else {
        return Ok(None);
    };

    Ok(limits
        .windows
        .iter()
        .filter(|window| {
            window
                .used_fraction
                .is_some_and(|used| used >= OFFER_AT_FRACTION)
        })
        .filter_map(|window| window.resets_at.as_deref()?.parse::<Timestamp>().ok())
        .map(Timestamp::as_second)
        .filter(|reset| *reset > now)
        .max())
}

pub fn offer_for(
    conn: &Connection,
    chat: ConversationId,
    now: i64,
) -> Result<Option<ResumeOffer>, OpError> {
    let Some(turn) = ended_on_limit(conn, chat)? else {
        return Ok(None);
    };
    let armed = open_resume(conn, chat.to_string(), turn.seq)?
        .map(armed_of)
        .transpose()?;
    let resets_at = match (reset_time(conn, chat, now)?, &armed) {
        (Some(reset), _) => Timestamp::from_second(reset)
            .map_err(|_| OpError::Persistence("reset time out of range".to_owned()))?
            .to_string(),
        /* armed task outlives the future-reset check */
        (None, Some(armed)) => armed.resumes_at.clone(),
        (None, None) => return Ok(None),
    };

    Ok(Some(ResumeOffer {
        run_id: turn.run_id,
        resets_at,
        armed,
    }))
}

fn armed_of(task: TaskRow) -> Result<ArmedResume, OpError> {
    let resumes_at = task
        .next_due_at
        .and_then(rfc3339_from_unix)
        .ok_or_else(|| OpError::Persistence("a waiting resume has no due time".to_owned()))?;

    Ok(ArmedResume {
        task_id: task.task_id,
        resumes_at,
    })
}

pub async fn create_resume(
    store: &Store,
    adapters: Arc<Adapters>,
    chat: ConversationId,
    body: ResumeAtReset,
    now: i64,
) -> Result<(ScheduleTaskView, bool), OpError> {
    store
        .write(move |tx| resume_in(tx, &adapters, chat, &body, now))
        .await
}

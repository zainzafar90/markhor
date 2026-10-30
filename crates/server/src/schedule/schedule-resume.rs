use std::sync::Arc;

use jiff::Timestamp;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::{
    CreateScheduleTask, DEFAULT_CATCH_UP_MINUTES, DEFAULT_LIMIT_GUARD_PERCENT, ResumeAtReset,
    ResumeOffer, ScheduleCreator, ScheduleTaskView,
};
use rusqlite::{Connection, OptionalExtension};

use crate::account::store::stored_account;
use crate::adapter_select::Adapters;
use crate::command::receipt::{parse_harness, parse_uuid};
use crate::op_error::OpError;
use crate::schedule::ops::create_in;
use crate::schedule::task_row::{open_resume, task_view};
use crate::store::handle::Store;
use crate::usage::limits_record::stored_limits;

const RESUME_PROMPT: &str = "Continue where you left off.";
const OFFER_AT_FRACTION: f64 = 0.95;
const MAX_TITLE_CHARS: usize = 70;

struct EndedTurn {
    run_id: RunId,
    seq: i64,
}

fn ended_on_limit(conn: &Connection, chat: ConversationId) -> Result<Option<EndedTurn>, OpError> {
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
    let Some(reset) = reset_time(conn, chat, now)? else {
        return Ok(None);
    };
    let resets_at = Timestamp::from_second(reset)
        .map_err(|_| OpError::Persistence("reset time out of range".to_owned()))?;

    Ok(Some(ResumeOffer {
        run_id: turn.run_id,
        resets_at: resets_at.to_string(),
    }))
}

fn resume_title(conn: &Connection, chat: ConversationId) -> Result<String, OpError> {
    let title: String = conn.query_row(
        "SELECT title FROM conversations WHERE conversation_id = ?1",
        [chat.to_string()],
        |row| row.get(0),
    )?;
    let clipped: String = title.chars().take(MAX_TITLE_CHARS).collect();

    Ok(format!("Resume: {clipped}"))
}

pub async fn create_resume(
    store: &Store,
    adapters: Arc<Adapters>,
    chat: ConversationId,
    body: ResumeAtReset,
    now: i64,
) -> Result<(ScheduleTaskView, bool), OpError> {
    store
        .write(move |tx| {
            let offer = offer_for(tx, chat, now)?;
            let turn = ended_on_limit(tx, chat)?;
            let (Some(offer), Some(turn)) = (offer, turn) else {
                return Err(stale());
            };

            if offer.run_id != body.run_id {
                return Err(stale());
            }

            if let Some(existing) = open_resume(tx, chat.to_string(), turn.seq)? {
                return Ok((task_view(tx, &existing)?, true));
            }

            let reset: Timestamp = offer
                .resets_at
                .parse()
                .map_err(|_| OpError::Persistence("offer time is unreadable".to_owned()))?;
            let minute = Timestamp::from_second(reset.as_second().div_euclid(60) * 60 + 60)
                .map_err(|_| OpError::invalid("that time is out of range"))?;
            let request = CreateScheduleTask {
                task_id: body.task_id,
                name: resume_title(tx, chat)?,
                prompt: RESUME_PROMPT.to_owned(),
                schedule: Schedule::Once {
                    at: minute.strftime("%Y-%m-%dT%H:%M").to_string(),
                },
                time_zone: "UTC".to_owned(),
                target: ScheduleTarget::Chat {
                    conversation_id: chat,
                },
                enabled: true,
                catch_up_minutes: DEFAULT_CATCH_UP_MINUTES,
                limit_guard_percent: DEFAULT_LIMIT_GUARD_PERCENT,
            };

            create_in(
                tx,
                &adapters,
                &request,
                ScheduleCreator::Person,
                now,
                Some(turn.seq),
            )
        })
        .await
}

fn stale() -> OpError {
    OpError::rejected(
        ErrorCode::RunMismatch,
        "that turn is no longer the chat's last, or its limit has no reset time",
    )
}

use jiff::Timestamp;
use markhor_contract::agent_controls::PermissionMode;
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::schedule_task::MAX_RUNS_PER_DAY;
use rusqlite::{Connection, OptionalExtension, params};

use crate::account::store::stored_account;
use crate::command::receipt::parse_harness;
use crate::conversation::controls::parse_mode;
use crate::op_error::OpError;
use crate::project::defaults::chat_account;
use crate::project::row::find_project;
use crate::schedule::task_row::TaskRow;
use crate::usage::limits_record::stored_limits;

const MAX_TASK_WORKTREES: u32 = 5;
const DAY_SECONDS: i64 = 86_400;

pub fn exists(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<bool, OpError> {
    Ok(conn
        .query_row(sql, params, |_| Ok(()))
        .optional()?
        .is_some())
}

pub type Whose = (Harness, Option<AccountId>);

pub fn chat_facts(
    conn: &Connection,
    task: &TaskRow,
    chat: &str,
) -> Result<Option<(Whose, PermissionMode)>, OpError> {
    let row: Option<(Option<String>, String, String, Option<String>)> = conn
        .query_row(
            "SELECT archived_at, harness, permission_mode, account_id FROM conversations
             WHERE conversation_id = ?1",
            [chat],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;

    match row {
        Some((None, harness, mode, account)) => Ok(Some((
            (parse_harness(&harness)?, stored_account(account)?),
            parse_mode(&mode)?,
        ))),
        _ => {
            tracing::info!(task_id = %task.task_id, "scheduled chat is gone");

            Ok(None)
        }
    }
}

pub fn last_ended_signed_out(
    conn: &Connection,
    (harness, account): Whose,
) -> Result<bool, OpError> {
    let reason: Option<Option<String>> = conn
        .query_row(
            "SELECT json_extract(envelope, '$.data.reason') FROM journal WHERE seq =
                (SELECT MAX(j.seq) FROM journal j
                 JOIN conversations c ON c.conversation_id = j.conversation_id
                 WHERE j.type = 'run.ended' AND c.harness = ?1
                   AND COALESCE(c.account_id, '') = ?2)",
            params![
                harness.as_str(),
                account.map(|id| id.to_string()).unwrap_or_default()
            ],
            |row| row.get(0),
        )
        .optional()?;

    Ok(reason.flatten().as_deref() == Some("signed_out"))
}

/* a reset window no longer counts */
pub fn limit_nearly_used(
    conn: &Connection,
    whose: Whose,
    percent: u32,
    now: i64,
) -> Result<bool, OpError> {
    let Some(limits) = stored_limits(conn, whose)? else {
        return Ok(false);
    };
    let threshold = f64::from(percent) / 100.0;

    Ok(limits.windows.iter().any(|window| {
        let reset = window
            .resets_at
            .as_deref()
            .and_then(|text| text.parse::<Timestamp>().ok())
            .is_some_and(|at| at.as_second() <= now);

        !reset && window.used_fraction.is_some_and(|used| used >= threshold)
    }))
}

pub fn project_whose(conn: &Connection, target: &ScheduleTarget) -> Result<Option<Whose>, OpError> {
    match target {
        ScheduleTarget::NewChat {
            project_id,
            harness,
            ..
        } => {
            let Some(stored) = find_project(conn, *project_id)? else {
                return Ok(harness.map(|harness| (harness, None)));
            };
            let harness = harness.unwrap_or(stored.project.default_harness);

            Ok(Some((
                harness,
                chat_account(conn, &stored.project, harness)?,
            )))
        }
        ScheduleTarget::Chat { .. } => Ok(None),
    }
}

pub fn over_daily_cap(conn: &Connection, task: &TaskRow, now: i64) -> Result<bool, OpError> {
    let sent: u32 = conn.query_row(
        "SELECT COUNT(*) FROM schedule_runs WHERE task_id = ?1 AND created_at > ?2
         AND state NOT IN ('skipped', 'missed')",
        rusqlite::params![task.task_id.to_string(), now - DAY_SECONDS],
        |row| row.get(0),
    )?;

    Ok(sent >= MAX_RUNS_PER_DAY)
}

pub fn over_worktree_cap(conn: &Connection, task: &TaskRow) -> Result<bool, OpError> {
    let live: u32 = conn.query_row(
        "SELECT COUNT(*) FROM worktrees w
         JOIN schedule_runs r ON r.conversation_id = w.conversation_id
         WHERE r.task_id = ?1 AND w.state <> 'removed'",
        [task.task_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(live >= MAX_TASK_WORKTREES)
}

pub fn moved_on(conn: &Connection, task: &TaskRow, chat: &str) -> Result<bool, OpError> {
    let Some(since) = task.moved_on_seq else {
        return Ok(false);
    };

    /* a switch, move or rewind also moves on */
    exists(
        conn,
        "SELECT 1 FROM receipts WHERE conversation_id = ?1 AND seq > ?2
         UNION ALL
         SELECT 1 FROM journal WHERE conversation_id = ?1 AND seq > ?2
         AND type IN ('conversation.agent_switched', 'conversation.moved_out',
             'conversation.rewound')
         LIMIT 1",
        rusqlite::params![chat, since],
    )
}

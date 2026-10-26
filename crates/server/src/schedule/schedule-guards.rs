use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension};
use zenro_contract::agent_controls::PermissionMode;
use zenro_contract::harness::Harness;
use zenro_contract::schedule_plan::ScheduleTarget;
use zenro_contract::schedule_task::MAX_RUNS_PER_DAY;

use crate::command::receipt::parse_harness;
use crate::conversation::controls::{agent_controls, parse_mode};
use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::schedule::task_row::TaskRow;
use crate::usage::limits_record::stored_limits;

/* a task keeps at most this many live worktrees of its own */
const MAX_TASK_WORKTREES: u32 = 5;
const DAY_SECONDS: i64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    StillRunning,
    ChatGone,
    MovedOn,
    SignedOut,
    LimitNearlyUsed,
    FullAccessChat,
    DailyCap,
    WorktreeCap,
}

impl Skip {
    pub fn reason(self) -> &'static str {
        match self {
            Self::StillRunning => "still running",
            Self::ChatGone => "chat gone",
            Self::MovedOn => "chat moved on",
            Self::SignedOut => "signed out",
            Self::LimitNearlyUsed => "limit nearly used",
            Self::FullAccessChat => "chat is in full access",
            Self::DailyCap => "daily run cap",
            Self::WorktreeCap => "worktree limit",
        }
    }

    /* the task stops itself when running on would be pointless */
    pub fn pauses_task(self) -> bool {
        matches!(self, Self::ChatGone | Self::MovedOn)
    }
}

fn exists(conn: &Connection, sql: &str, params: impl rusqlite::Params) -> Result<bool, OpError> {
    Ok(conn
        .query_row(sql, params, |_| Ok(()))
        .optional()?
        .is_some())
}

fn chat_facts(
    conn: &Connection,
    task: &TaskRow,
    chat: &str,
) -> Result<Option<(Harness, PermissionMode)>, OpError> {
    let row: Option<(Option<String>, String, String)> = conn
        .query_row(
            "SELECT archived_at, harness, permission_mode FROM conversations
             WHERE conversation_id = ?1",
            [chat],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    match row {
        Some((None, harness, mode)) => Ok(Some((parse_harness(&harness)?, parse_mode(&mode)?))),
        _ => {
            tracing::info!(task_id = %task.task_id, "scheduled chat is gone");

            Ok(None)
        }
    }
}

fn last_ended_signed_out(conn: &Connection, harness: Harness) -> Result<bool, OpError> {
    let reason: Option<Option<String>> = conn
        .query_row(
            "SELECT json_extract(j.envelope, '$.data.reason') FROM journal j
             JOIN conversations c ON c.conversation_id = j.conversation_id
             WHERE j.type = 'run.ended' AND c.harness = ?1 ORDER BY j.seq DESC LIMIT 1",
            [harness.as_str()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(reason.flatten().as_deref() == Some("signed_out"))
}

/* a window that already reset no longer counts */
fn limit_nearly_used(
    conn: &Connection,
    harness: Harness,
    percent: u32,
    now: i64,
) -> Result<bool, OpError> {
    let Some(limits) = stored_limits(conn, harness)? else {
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

fn project_harness(conn: &Connection, target: &ScheduleTarget) -> Result<Option<Harness>, OpError> {
    match target {
        ScheduleTarget::NewChat {
            harness: Some(harness),
            ..
        } => Ok(Some(*harness)),
        ScheduleTarget::NewChat {
            project_id,
            harness: None,
            ..
        } => Ok(find_project(conn, *project_id)?.map(|stored| stored.project.default_harness)),
        ScheduleTarget::Chat { .. } => Ok(None),
    }
}

fn over_daily_cap(conn: &Connection, task: &TaskRow, now: i64) -> Result<bool, OpError> {
    let sent: u32 = conn.query_row(
        "SELECT COUNT(*) FROM schedule_runs WHERE task_id = ?1 AND created_at > ?2
         AND state NOT IN ('skipped', 'missed')",
        rusqlite::params![task.task_id.to_string(), now - DAY_SECONDS],
        |row| row.get(0),
    )?;

    Ok(sent >= MAX_RUNS_PER_DAY)
}

fn over_worktree_cap(conn: &Connection, task: &TaskRow) -> Result<bool, OpError> {
    let live: u32 = conn.query_row(
        "SELECT COUNT(*) FROM worktrees w
         JOIN schedule_runs r ON r.conversation_id = w.conversation_id
         WHERE r.task_id = ?1 AND w.state <> 'removed'",
        [task.task_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(live >= MAX_TASK_WORKTREES)
}

fn moved_on(conn: &Connection, task: &TaskRow, chat: &str) -> Result<bool, OpError> {
    let Some(since) = task.moved_on_seq else {
        return Ok(false);
    };

    exists(
        conn,
        "SELECT 1 FROM receipts WHERE conversation_id = ?1 AND seq > ?2 LIMIT 1",
        rusqlite::params![chat, since],
    )
}

/* first failing check wins; none means the run may go */
pub fn check_guards(conn: &Connection, task: &TaskRow, now: i64) -> Result<Option<Skip>, OpError> {
    let open = exists(
        conn,
        "SELECT 1 FROM schedule_runs WHERE task_id = ?1
         AND state IN ('pending', 'queued', 'running') LIMIT 1",
        [task.task_id.to_string()],
    )?;

    if open {
        return Ok(Some(Skip::StillRunning));
    }

    let mut harness = project_harness(conn, &task.target)?;

    if let ScheduleTarget::Chat { conversation_id } = &task.target {
        let chat = conversation_id.to_string();
        let Some((chat_harness, mode)) = chat_facts(conn, task, &chat)? else {
            return Ok(Some(Skip::ChatGone));
        };

        if moved_on(conn, task, &chat)? {
            return Ok(Some(Skip::MovedOn));
        }

        if mode == PermissionMode::FullAccess
            && agent_controls(chat_harness).native_mode != PermissionMode::FullAccess
        {
            return Ok(Some(Skip::FullAccessChat));
        }

        harness = Some(chat_harness);
    }

    if let Some(harness) = harness {
        if last_ended_signed_out(conn, harness)? {
            return Ok(Some(Skip::SignedOut));
        }

        if limit_nearly_used(conn, harness, task.limit_guard_percent, now)? {
            return Ok(Some(Skip::LimitNearlyUsed));
        }
    }

    if over_daily_cap(conn, task, now)? {
        return Ok(Some(Skip::DailyCap));
    }

    let worktree = matches!(
        task.target,
        ScheduleTarget::NewChat {
            mode: zenro_contract::write::ConversationMode::Worktree,
            ..
        }
    );

    if worktree && over_worktree_cap(conn, task)? {
        return Ok(Some(Skip::WorktreeCap));
    }

    Ok(None)
}

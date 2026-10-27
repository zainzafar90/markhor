use rusqlite::Connection;
use zenro_contract::agent_controls::PermissionMode;
use zenro_contract::harness::Harness;
use zenro_contract::schedule_plan::ScheduleTarget;
use zenro_contract::write::ConversationMode;

use crate::conversation::controls::agent_controls;
use crate::op_error::OpError;
use crate::schedule::guard_facts::{
    chat_facts, exists, last_ended_signed_out, limit_nearly_used, moved_on, over_daily_cap,
    over_worktree_cap, project_harness,
};
use crate::schedule::task_row::TaskRow;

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

    pub fn pauses_task(self) -> bool {
        matches!(self, Self::ChatGone | Self::MovedOn)
    }
}

/* only the agent's own start may run unattended in full access */
pub fn over_unattended_cap(harness: Harness, mode: PermissionMode) -> bool {
    mode == PermissionMode::FullAccess
        && agent_controls(harness).native_mode != PermissionMode::FullAccess
}

/* checked again when dispatch claims the command */
pub fn scheduled_over_cap(
    conn: &Connection,
    command_id: &str,
    harness: Harness,
    mode: PermissionMode,
) -> Result<bool, OpError> {
    if !over_unattended_cap(harness, mode) {
        return Ok(false);
    }

    exists(
        conn,
        "SELECT 1 FROM schedule_runs WHERE command_id = ?1",
        [command_id],
    )
}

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

        if over_unattended_cap(chat_harness, mode) {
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
            mode: ConversationMode::Worktree,
            ..
        }
    );

    if worktree && over_worktree_cap(conn, task)? {
        return Ok(Some(Skip::WorktreeCap));
    }

    Ok(None)
}

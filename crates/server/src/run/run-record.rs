use rusqlite::{Connection, params};
use zenro_contract::block::{run_status_block_id, user_block_id};
use zenro_contract::command::CommandStatus;
use zenro_contract::event::{Event, RunEndStatus};
use zenro_contract::ids::{BlockId, CommandId, ConversationId, NativeSessionId, RunId};
use zenro_contract::run_end::EndReason;

use crate::approval::expire::expire_run_approvals;
use crate::command::status::set_status;
use crate::handoff::start::{on_run_settled, on_run_started, run_delivered};
use crate::history::block_write::{BlockRow, append_block_text, insert_block, move_block_to_end};
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::process::record::clear_process;
use crate::question::expire::expire_run_questions;
use crate::queue::state::pause_queue;
use crate::rewind::cut::settle_on_start;
use crate::run::end_status::end_status_text;
use crate::run::steer::settle_missed_steers;
use crate::store::open::EnvironmentMeta;

#[derive(Debug, Clone, Copy)]
pub struct RunScope {
    pub meta: EnvironmentMeta,
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub run_id: RunId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeltaKind {
    Text,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    Ended {
        status: RunEndStatus,
        error: Option<String>,
        reason: Option<EndReason>,
    },
    Unknown {
        reason: String,
    },
}

impl RunScope {
    pub fn journal(&self, conn: &Connection, at: &str, event: Event) -> Result<(), OpError> {
        let new = NewEvent {
            conversation_id: self.conversation_id,
            run_id: Some(self.run_id),
            command_id: Some(self.command_id),
            event,
        };

        append(conn, self.meta, at, new).map(|_| ())
    }

    pub(crate) fn block(&self, block_id: String, kind: &'static str) -> BlockRow {
        BlockRow {
            block_id,
            command_id: Some(self.command_id),
            run_id: Some(self.run_id),
            kind,
            ..BlockRow::default()
        }
    }
}

pub fn record_started(
    conn: &Connection,
    scope: &RunScope,
    native_session_id: NativeSessionId,
    model: String,
) -> Result<(), OpError> {
    let at = now(conn)?;

    set_status(conn, scope.command_id, CommandStatus::Running)?;
    move_block_to_end(
        conn,
        scope.conversation_id,
        &user_block_id(scope.command_id),
    )?;
    conn.execute(
        "UPDATE conversations SET resume_session_id = ?2 WHERE conversation_id = ?1",
        params![scope.conversation_id.to_string(), native_session_id.0],
    )?;
    /* before settle_on_start clears the cut */
    on_run_started(conn, scope.conversation_id, &native_session_id)?;
    settle_on_start(conn, scope.conversation_id)?;

    scope.journal(
        conn,
        &at,
        Event::RunStarted {
            native_session_id,
            model,
        },
    )
}

pub fn record_delta(
    conn: &Connection,
    scope: &RunScope,
    kind: DeltaKind,
    block_id: BlockId,
    text: String,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let (block_kind, event) = match kind {
        DeltaKind::Text => (
            "assistant_text",
            Event::RunText {
                block_id: block_id.clone(),
                text: text.clone(),
            },
        ),
        DeltaKind::Reasoning => (
            "reasoning",
            Event::RunReasoning {
                block_id: block_id.clone(),
                text: text.clone(),
            },
        ),
    };

    append_block_text(
        conn,
        scope.conversation_id,
        scope.block(block_id.0, block_kind),
        &text,
    )?;

    scope.journal(conn, &at, event)
}

/* dispatch step 4: end, then pause unless completed */
pub fn record_end(conn: &Connection, scope: &RunScope, outcome: RunOutcome) -> Result<(), OpError> {
    let at = now(conn)?;

    expire_run_approvals(conn, scope.meta, scope.run_id)?;
    expire_run_questions(conn, scope.meta, scope.run_id)?;
    clear_process(conn, scope.run_id)?;
    settle_missed_steers(conn, scope, &at, &outcome)?;

    let completed = matches!(
        &outcome,
        RunOutcome::Ended {
            status: RunEndStatus::Completed,
            ..
        }
    );

    match outcome {
        RunOutcome::Ended {
            status,
            error,
            reason,
        } => {
            let (command_status, pause_reason) = match status {
                RunEndStatus::Completed => (CommandStatus::Completed, None),
                RunEndStatus::Failed => (CommandStatus::Failed, Some("run failed")),
                RunEndStatus::Interrupted => (CommandStatus::Interrupted, Some("run interrupted")),
            };
            let row = BlockRow {
                run_status: Some(end_status_text(status)),
                error: error.clone(),
                end_reason: reason.map(EndReason::as_str),
                ..scope.block(run_status_block_id(scope.run_id).0, "run_status")
            };

            set_status(conn, scope.command_id, command_status)?;
            insert_block(conn, scope.conversation_id, row)?;
            scope.journal(
                conn,
                &at,
                Event::RunEnded {
                    status,
                    error,
                    reason,
                },
            )?;

            if let Some(reason) = pause_reason {
                pause_queue(conn, scope.meta, &at, scope.conversation_id, reason)?;
            }
        }
        RunOutcome::Unknown { reason } => {
            set_status(conn, scope.command_id, CommandStatus::DispatchUnknown)?;
            scope.journal(conn, &at, Event::RunDispatchUnknown { reason })?;
            pause_queue(
                conn,
                scope.meta,
                &at,
                scope.conversation_id,
                "dispatch unknown",
            )?;
        }
    }

    let delivered = run_delivered(conn, scope.run_id, completed)?;

    on_run_settled(conn, scope.conversation_id, delivered)
}

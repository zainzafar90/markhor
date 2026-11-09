use markhor_contract::block::user_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, EventEnvelope, RunEndStatus};
use markhor_contract::ids::{BlockId, CommandId, ConversationId, NativeSessionId, RunId};
use markhor_contract::run_end::EndReason;
use rusqlite::Connection;

use crate::command::status::set_status;
use crate::handoff::start::project_run_started;
use crate::history::block_write::{BlockRow, append_block_text, move_block_to_end};
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

#[path = "run-record-agent.rs"]
mod agent;
#[path = "run-record-end.rs"]
mod end;

pub use end::{record_end, record_end_keeping_process};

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
        self.journal_envelope(conn, at, event).map(|_| ())
    }

    pub fn journal_envelope(
        &self,
        conn: &Connection,
        at: &str,
        event: Event,
    ) -> Result<EventEnvelope, OpError> {
        let new = NewEvent {
            conversation_id: self.conversation_id,
            run_id: Some(self.run_id),
            command_id: Some(self.command_id),
            event,
        };

        append(conn, self.meta, at, new)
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
    project_run_started(conn, scope.conversation_id, &native_session_id)?;

    let (harness, acp_agent) = match agent::run_agent(conn, scope.run_id)? {
        Some((harness, acp_agent)) => (Some(harness), acp_agent),
        None => (None, None),
    };

    scope.journal(
        conn,
        &at,
        Event::RunStarted {
            native_session_id,
            model,
            harness,
            acp_agent,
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

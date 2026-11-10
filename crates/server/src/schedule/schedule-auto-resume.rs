use std::sync::Arc;

use markhor_contract::block::notice_block_id;
use markhor_contract::conversation_marks::{MarkChange, MarksReply};
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::run_end::{NoticeKind, RunNotice};
use markhor_contract::schedule_task::ResumeAtReset;
use rusqlite::{Connection, OptionalExtension, params};

use crate::adapter_select::Adapters;
use crate::conversation::marks::mark_in;
use crate::op_error::OpError;
use crate::run::notice::record_notice;
use crate::run::record::RunScope;
use crate::schedule::guard_facts::exists;
use crate::schedule::ids::auto_resume_task_id;
use crate::schedule::resume::{ended_on_limit, offer_for};
use crate::schedule::resume_arm::resume_in;
use crate::store::handle::Store;

pub const MAX_AUTO_RESUMES: i64 = 3;
/* past any adapter notice index */
const NOTICE_INDEX: u32 = u32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoArm {
    Armed,
    Skipped,
    LoopBound,
}

fn auto_resume_on(conn: &Connection, chat: ConversationId) -> Result<bool, OpError> {
    let on: Option<bool> = conn
        .query_row(
            "SELECT auto_resume FROM conversations WHERE conversation_id = ?1",
            [chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(on == Some(true))
}

/* a queued message, steer or stop came after */
fn sent_after_turn(conn: &Connection, chat: ConversationId, run: RunId) -> Result<bool, OpError> {
    exists(
        conn,
        "SELECT 1 FROM receipts r WHERE r.conversation_id = ?1 AND r.seq >
            (SELECT c.seq FROM run_dispatches d JOIN receipts c ON c.command_id = d.command_id
             WHERE d.run_id = ?2)",
        params![chat.to_string(), run.to_string()],
    )
}

/* manual or auto, waiting or fired */
fn turn_has_resume(conn: &Connection, chat: ConversationId, end_seq: i64) -> Result<bool, OpError> {
    exists(
        conn,
        "SELECT 1 FROM schedule_tasks WHERE target_conversation_id = ?1 AND moved_on_seq = ?2",
        params![chat.to_string(), end_seq],
    )
}

/* resume-sent limit turns in a row */
pub fn resumes_in_a_row(conn: &Connection, end_seq: i64) -> Result<i64, OpError> {
    Ok(conn.query_row(
        "WITH RECURSIVE chain (end_seq, depth) AS (
             SELECT ?1, 0
             UNION ALL
             SELECT t.moved_on_seq, chain.depth + 1 FROM chain
             JOIN journal j ON j.seq = chain.end_seq
             JOIN run_dispatches d ON d.run_id = j.run_id
             JOIN schedule_runs r ON r.command_id = d.command_id
             JOIN schedule_tasks t ON t.task_id = r.task_id
             WHERE t.moved_on_seq IS NOT NULL AND chain.depth < ?2
         )
         SELECT MAX(depth) FROM chain",
        params![end_seq, MAX_AUTO_RESUMES],
        |row| row.get(0),
    )?)
}

pub fn arm_auto_resume(
    tx: &Connection,
    adapters: &Adapters,
    chat: ConversationId,
    now: i64,
) -> Result<AutoArm, OpError> {
    if !auto_resume_on(tx, chat)? {
        return Ok(AutoArm::Skipped);
    }

    let (Some(offer), Some(turn)) = (offer_for(tx, chat, now)?, ended_on_limit(tx, chat)?) else {
        return Ok(AutoArm::Skipped);
    };

    if turn_has_resume(tx, chat, turn.seq)? || sent_after_turn(tx, chat, turn.run_id)? {
        return Ok(AutoArm::Skipped);
    }

    if resumes_in_a_row(tx, turn.seq)? >= MAX_AUTO_RESUMES {
        return Ok(AutoArm::LoopBound);
    }

    let body = ResumeAtReset {
        task_id: auto_resume_task_id(chat, turn.seq),
        run_id: offer.run_id,
    };

    resume_in(tx, adapters, chat, &body, now)?;

    Ok(AutoArm::Armed)
}

/* same write as run.ended */
pub fn arm_after_end(
    tx: &Connection,
    adapters: &Adapters,
    scope: &RunScope,
    now: i64,
) -> Result<bool, OpError> {
    let text = match arm_auto_resume(tx, adapters, scope.conversation_id, now) {
        Ok(AutoArm::Armed) => return Ok(true),
        Ok(AutoArm::Skipped) => return Ok(false),
        Ok(AutoArm::LoopBound) => format!(
            "Auto-resume stopped after {MAX_AUTO_RESUMES} tries. Resume by hand when the limit resets."
        ),
        Err(OpError::Rejected { message, .. }) => format!("Auto-resume was not set: {message}"),
        Err(error) => return Err(error),
    };

    tracing::info!(run_id = %scope.run_id, %text, "auto-resume not armed");

    let notice = RunNotice {
        kind: NoticeKind::AutoResumeStopped,
        text,
    };

    record_notice(
        tx,
        scope,
        notice_block_id(scope.run_id, NOTICE_INDEX),
        notice,
    )?;

    Ok(false)
}

/* only a waiting auto task; manual ones stay */
fn disarm(tx: &Connection, chat: ConversationId) -> Result<(), OpError> {
    let mut statement = tx.prepare_cached(
        "SELECT task_id, moved_on_seq FROM schedule_tasks
         WHERE target_conversation_id = ?1 AND enabled = 1 AND moved_on_seq IS NOT NULL",
    )?;
    let waiting = statement
        .query_map([chat.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    for (task_id, end_seq) in waiting {
        if task_id != auto_resume_task_id(chat, end_seq).to_string() {
            continue;
        }

        tx.execute("DELETE FROM schedule_runs WHERE task_id = ?1", [&task_id])?;
        tx.execute("DELETE FROM schedule_tasks WHERE task_id = ?1", [&task_id])?;
    }

    Ok(())
}

/* flag and armed task change together */
pub async fn mark_auto_resume(
    store: &Store,
    adapters: Arc<Adapters>,
    chat: ConversationId,
    on: bool,
    now: i64,
) -> Result<MarksReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            let reply = mark_in(tx, meta, chat, MarkChange::AutoResume { auto_resume: on })?;

            if on {
                arm_auto_resume(tx, &adapters, chat, now)?;
            } else {
                disarm(tx, chat)?;
            }

            Ok(reply)
        })
        .await
}

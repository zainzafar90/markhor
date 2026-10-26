use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{ConversationId, RunId};

use crate::command::receipt::parse_uuid;

use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChildTurn {
    Working,
    /* an approval, a question, a failed run or a paused queue */
    WaitingForPerson(&'static str),
    /* completed, failed or interrupted */
    Ended { status: String, run_id: String },
    /* nothing was ever sent or finished */
    Idle,
}

const PENDING_ASK: &str =
    "SELECT EXISTS (SELECT 1 FROM approvals WHERE conversation_id = ?1 AND status = 'pending')
    OR EXISTS (SELECT 1 FROM questions WHERE conversation_id = ?1 AND status = 'pending')";

const COMMAND_STATE: &str = "SELECT
    EXISTS (SELECT 1 FROM command_states WHERE conversation_id = ?1
            AND status IN ('dispatching', 'running')),
    EXISTS (SELECT 1 FROM command_states WHERE conversation_id = ?1 AND status = 'queued'),
    EXISTS (SELECT 1 FROM command_states WHERE conversation_id = ?1
            AND status = 'dispatch_unknown'),
    (SELECT queue_paused_reason IS NOT NULL FROM conversations WHERE conversation_id = ?1)";

pub fn child_turn(conn: &Connection, chat: ConversationId) -> Result<ChildTurn, OpError> {
    let id = chat.to_string();
    let asking: bool = conn.query_row(PENDING_ASK, [&id], |row| row.get(0))?;

    if asking {
        return Ok(ChildTurn::WaitingForPerson(
            "it asks for an approval or an answer",
        ));
    }

    let (running, queued, unknown, paused): (bool, bool, bool, bool) =
        conn.query_row(COMMAND_STATE, [&id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;

    if unknown {
        return Ok(ChildTurn::WaitingForPerson(
            "a person must settle its last send",
        ));
    }

    if running {
        return Ok(ChildTurn::Working);
    }

    /* a pause with nothing queued is just how a stopped run rests */
    if queued && paused {
        return Ok(ChildTurn::WaitingForPerson("its queue is paused"));
    }

    if queued {
        return Ok(ChildTurn::Working);
    }

    Ok(
        last_ended(conn, &id)?.map_or(ChildTurn::Idle, |(status, run_id)| ChildTurn::Ended {
            status,
            run_id,
        }),
    )
}

/* newest first, by the order the commands were accepted */
const ENDED_TURNS: &str = "SELECT s.status, s.run_id FROM command_states s
    JOIN receipts r ON r.command_id = s.command_id
    WHERE s.conversation_id = ?1 AND s.run_id IS NOT NULL
    AND s.status IN ('completed', 'failed', 'interrupted')
    ORDER BY r.seq DESC LIMIT ?2";

fn last_ended(conn: &Connection, chat: &str) -> Result<Option<(String, String)>, OpError> {
    Ok(conn
        .query_row(ENDED_TURNS, params![chat, 1], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?)
}

pub fn ended_turns(
    conn: &Connection,
    chat: ConversationId,
    count: u32,
) -> Result<Vec<(String, String)>, OpError> {
    let mut statement = conn.prepare_cached(ENDED_TURNS)?;
    let rows = statement.query_map(params![chat.to_string(), count], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?;

    Ok(rows.collect::<Result<_, _>>()?)
}

/* the last assistant block of the run is its answer */
pub fn final_text(
    conn: &Connection,
    chat: ConversationId,
    run_id: &str,
) -> Result<String, OpError> {
    let text: Option<Option<String>> = conn
        .query_row(
            "SELECT text FROM blocks WHERE conversation_id = ?1 AND run_id = ?2
             AND kind = 'assistant_text' ORDER BY ordinal DESC LIMIT 1",
            params![chat.to_string(), run_id],
            |row| row.get(0),
        )
        .optional()?;

    Ok(text.flatten().unwrap_or_default())
}

/* the run an interrupt must name */
pub fn active_run(conn: &Connection, chat: ConversationId) -> Result<Option<RunId>, OpError> {
    let run: Option<String> = conn
        .query_row(
            "SELECT run_id FROM command_states WHERE conversation_id = ?1
             AND status IN ('dispatching', 'running') AND run_id IS NOT NULL",
            [chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    run.map(|id| parse_uuid(&id).map(RunId)).transpose()
}

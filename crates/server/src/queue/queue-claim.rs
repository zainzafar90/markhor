use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::agent_controls::TurnControls;
use zenro_contract::chat_settings::Subagents;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, ConversationId, NativeSessionId, RunId};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::conversation::controls::{effort_arg, parse_mode, parse_plan};
use crate::conversation::create::DEFAULT_MODEL;
use crate::conversation::settings::parse_subagents;
use crate::journal::append::now;
use crate::op_error::OpError;

#[derive(Debug, Clone)]
pub struct Claim {
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub run_id: RunId,
    pub harness: Harness,
    pub text: String,
    pub model: Option<String>,
    pub cwd: String,
    pub native_session_id: NativeSessionId,
    pub resume: bool,
    pub subagents: Subagents,
    pub controls: TurnControls,
}

const READY: &str = "q.status = 'queued' AND c.queue_paused_reason IS NULL
    AND NOT EXISTS (SELECT 1 FROM command_states a WHERE a.conversation_id = q.conversation_id
                    AND a.status IN ('dispatching', 'running'))";

/* each with its folder, which a git action may hold */
pub fn ready_conversations(conn: &Connection) -> Result<Vec<(ConversationId, String)>, OpError> {
    let sql = format!(
        "SELECT DISTINCT q.conversation_id, c.cwd FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id WHERE {READY}"
    );
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
    let mut ready = Vec::new();

    for row in rows {
        let (id, cwd) = row?;

        ready.push((ConversationId(parse_uuid(&id)?), cwd));
    }

    Ok(ready)
}

/* dispatch step 1: claim and mark dispatching */
pub fn claim_next(
    conn: &Connection,
    conversation_id: ConversationId,
    run_id: RunId,
) -> Result<Option<Claim>, OpError> {
    let sql = format!(
        "SELECT q.command_id, COALESCE(q.edited_text, r.text), r.snapshot_model, r.cwd,
                c.native_session_id, c.resume_session_id, c.harness, c.subagents,
                c.permission_mode, c.plan, c.effort
         FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id
         JOIN receipts r ON r.command_id = q.command_id
         WHERE q.conversation_id = ?1 AND {READY}
         ORDER BY q.queue_position LIMIT 1"
    );
    let next = conn
        .query_row(&sql, params![conversation_id.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                [row.get::<_, String>(8)?, row.get(9)?, row.get(10)?],
            ))
        })
        .optional()?;

    let Some((command_id, text, model, cwd, generated, reported, harness, subagents, controls)) =
        next
    else {
        return Ok(None);
    };

    let resume = reported.is_some();
    let native_session_id = reported.unwrap_or(generated);

    let claimed = conn.execute(
        "UPDATE command_states SET status = 'dispatching', run_id = ?2
         WHERE command_id = ?1 AND status = 'queued'",
        params![command_id, run_id.to_string()],
    )?;

    if claimed != 1 {
        return Ok(None);
    }

    conn.execute(
        "INSERT INTO run_dispatches (run_id, command_id, native_session_id, resume, dispatched_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            run_id.to_string(),
            command_id,
            native_session_id,
            resume,
            now(conn)?
        ],
    )?;

    Ok(Some(Claim {
        conversation_id,
        command_id: CommandId(parse_uuid(&command_id)?),
        run_id,
        harness: parse_harness(&harness)?,
        text,
        model: (model != DEFAULT_MODEL).then_some(model),
        cwd,
        native_session_id: NativeSessionId(native_session_id),
        resume,
        subagents: parse_subagents(&subagents)?,
        controls: parse_controls(controls)?,
    }))
}

fn parse_controls([mode, plan, effort]: [String; 3]) -> Result<TurnControls, OpError> {
    Ok(TurnControls {
        permission_mode: parse_mode(&mode)?,
        plan: parse_plan(&plan)?,
        effort: effort_arg(effort),
    })
}

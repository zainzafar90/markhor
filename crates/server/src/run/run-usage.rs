use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::usage::{ModelUsage, TokenCounts, Usage};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;

/* the session total last seen, per agent session */
pub struct Checkpoint {
    pub session: String,
    pub usage: Option<Usage>,
}

/* fills run from totals when the agent gave only totals */
pub fn record_usage(conn: &Connection, scope: &RunScope, usage: Usage) -> Result<(), OpError> {
    let fresh = fresh_session(conn, scope)?;
    let earlier = checkpoint(conn, scope.conversation_id)?;
    let usage = with_runs(
        usage,
        earlier.as_ref().and_then(|c| c.usage.as_ref()),
        fresh,
    );

    save_checkpoint(conn, scope.conversation_id, &usage)?;
    scope.journal(conn, &now(conn)?, Event::RunUsage(usage))
}

/* fresh: no earlier turn in this session */
pub fn with_runs(mut usage: Usage, earlier: Option<&Usage>, fresh: bool) -> Usage {
    if usage.run.is_none() {
        usage.run = derived(usage.session, earlier.and_then(|e| e.session), fresh);
    }

    for model in &mut usage.models {
        if model.run.is_none() {
            let before = earlier.and_then(|e| model_session(&e.models, &model.model));

            model.run = derived(model.session, before, fresh);
        }
    }

    usage
}

/* a total that went backwards was reset: unknown */
fn derived(
    now: Option<TokenCounts>,
    before: Option<TokenCounts>,
    fresh: bool,
) -> Option<TokenCounts> {
    let now = now?;

    match before {
        Some(before) => now.since(&before),
        None if fresh => Some(now),
        None => None,
    }
}

fn model_session(models: &[ModelUsage], name: &str) -> Option<TokenCounts> {
    models
        .iter()
        .find(|model| model.model == name)
        .and_then(|model| model.session)
}

fn fresh_session(conn: &Connection, scope: &RunScope) -> Result<bool, OpError> {
    let resume: Option<bool> = conn
        .query_row(
            "SELECT resume FROM run_dispatches WHERE run_id = ?1",
            params![scope.run_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(resume == Some(false))
}

/* keyed by the agent session the run started */
pub fn checkpoint(conn: &Connection, id: ConversationId) -> Result<Option<Checkpoint>, OpError> {
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT c.resume_session_id, u.usage FROM conversations c
             LEFT JOIN usage_checkpoints u ON u.conversation_id = c.conversation_id
                 AND u.native_session_id = c.resume_session_id
             WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let Some((Some(session), stored)) = row else {
        return Ok(None);
    };
    let usage = stored.map(|text| serde_json::from_str(&text)).transpose()?;

    Ok(Some(Checkpoint { session, usage }))
}

pub fn save_checkpoint(
    conn: &Connection,
    id: ConversationId,
    usage: &Usage,
) -> Result<(), OpError> {
    if usage.session.is_none() {
        return Ok(());
    }

    let Some(found) = checkpoint(conn, id)? else {
        return Ok(());
    };

    conn.execute(
        "INSERT INTO usage_checkpoints (conversation_id, native_session_id, usage)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (conversation_id, native_session_id) DO UPDATE SET usage = excluded.usage",
        params![id.to_string(), found.session, serde_json::to_string(usage)?],
    )?;

    Ok(())
}

#[cfg(test)]
#[path = "run-usage-tests.rs"]
mod tests;

use markhor_contract::agent_cli::{AgentUpdateView, UpdateOutcome};
use markhor_contract::harness::Harness;
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;

const MAX_MESSAGE_CHARS: usize = 300;

fn outcome_text(outcome: UpdateOutcome) -> Result<String, OpError> {
    serde_json::to_value(outcome)
        .map_err(|error| OpError::Persistence(format!("update outcome not encoded: {error}")))?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| OpError::Persistence("update outcome is not text".to_owned()))
}

fn outcome_of(text: String) -> Result<UpdateOutcome, OpError> {
    serde_json::from_value(serde_json::Value::String(text))
        .map_err(|error| OpError::Persistence(format!("stored update outcome unknown: {error}")))
}

fn bounded(line: &str) -> String {
    line.chars().take(MAX_MESSAGE_CHARS).collect()
}

/* a running update has no result yet; skip it */
pub fn save_update(
    conn: &Connection,
    harness: Harness,
    method: &str,
    view: &AgentUpdateView,
) -> Result<(), OpError> {
    let Some(ended_at) = view.ended_at.as_deref() else {
        return Ok(());
    };

    conn.execute(
        "INSERT OR REPLACE INTO agent_updates
         (harness, method, outcome, from_version, to_version, exit_code, message, started_at, ended_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            harness.as_str(),
            method,
            outcome_text(view.outcome)?,
            view.from_version,
            view.to_version,
            view.exit_code,
            view.last_line.as_deref().map(bounded),
            view.started_at,
            ended_at,
        ],
    )?;

    Ok(())
}

/* the output tail is not kept; it reads empty */
pub fn load_update(
    conn: &Connection,
    harness: Harness,
) -> Result<Option<AgentUpdateView>, OpError> {
    let row = conn
        .query_row(
            "SELECT outcome, from_version, to_version, exit_code, message, started_at, ended_at
             FROM agent_updates WHERE harness = ?1",
            [harness.as_str()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            },
        )
        .optional()?;

    row.map(
        |(outcome, from_version, to_version, exit_code, last_line, started_at, ended_at)| {
            Ok(AgentUpdateView {
                outcome: outcome_of(outcome)?,
                from_version,
                to_version,
                exit_code,
                last_line,
                output: String::new(),
                started_at,
                ended_at: Some(ended_at),
            })
        },
    )
    .transpose()
}

#[cfg(test)]
#[path = "agent-cli-update-saved-tests.rs"]
mod tests;

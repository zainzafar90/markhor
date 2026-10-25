use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::event::Event;
use zenro_contract::harness::Harness;
use zenro_contract::usage_limits::{ObservedLimits, UsageLimits};

use crate::command::receipt::parse_harness;
use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::store::open::EnvironmentMeta;

/* an unchanged reading this recent is not journaled */
const QUIET_SECONDS: f64 = 60.0;

/* omitted windows and plan keep last values */
pub fn merge_limits(
    previous: Option<&UsageLimits>,
    observed: ObservedLimits,
    harness: Harness,
    at: &str,
) -> UsageLimits {
    let mut windows = previous.map(|p| p.windows.clone()).unwrap_or_default();

    for window in observed.windows {
        match windows.iter_mut().find(|known| known.id == window.id) {
            Some(known) => *known = window,
            None => windows.push(window),
        }
    }

    UsageLimits {
        harness,
        windows,
        plan: observed
            .plan
            .or_else(|| previous.and_then(|p| p.plan.clone())),
        observed_at: at.to_owned(),
    }
}

/* previous: stored reading and age in seconds */
pub fn should_journal(previous: Option<(&UsageLimits, f64)>, next: &UsageLimits) -> bool {
    let Some((previous, age)) = previous else {
        return true;
    };

    previous.windows != next.windows || previous.plan != next.plan || age >= QUIET_SECONDS
}

/* journals the merged reading; false when skipped */
pub fn record_limits(
    conn: &Connection,
    meta: EnvironmentMeta,
    harness: Harness,
    observed: ObservedLimits,
) -> Result<bool, OpError> {
    let at = now(conn)?;
    let previous = stored_with_age(conn, harness)?;
    let next = merge_limits(previous.as_ref().map(|(l, _)| l), observed, harness, &at);

    if !should_journal(previous.as_ref().map(|(l, age)| (l, *age)), &next) {
        return Ok(false);
    }

    append_project(conn, meta, &at, Event::UsageLimitsObserved(next.clone()))?;
    store_limits(conn, &next)?;

    Ok(true)
}

/* a turn's frames count for its chat's agent */
pub fn record_run_limits(
    conn: &Connection,
    scope: &RunScope,
    observed: ObservedLimits,
) -> Result<(), OpError> {
    let harness: String = conn.query_row(
        "SELECT harness FROM conversations WHERE conversation_id = ?1",
        params![scope.conversation_id.to_string()],
        |row| row.get(0),
    )?;

    record_limits(conn, scope.meta, parse_harness(&harness)?, observed).map(|_| ())
}

pub fn store_limits(conn: &Connection, limits: &UsageLimits) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO usage_limits (harness, limits) VALUES (?1, ?2)
         ON CONFLICT (harness) DO UPDATE SET limits = excluded.limits",
        params![limits.harness.as_str(), serde_json::to_string(limits)?],
    )?;

    Ok(())
}

pub fn stored_limits(conn: &Connection, harness: Harness) -> Result<Option<UsageLimits>, OpError> {
    Ok(stored_with_age(conn, harness)?.map(|(limits, _)| limits))
}

fn stored_with_age(
    conn: &Connection,
    harness: Harness,
) -> Result<Option<(UsageLimits, f64)>, OpError> {
    let row: Option<(String, Option<f64>)> = conn
        .query_row(
            "SELECT limits, (julianday('now') - julianday(json_extract(limits, '$.observed_at')))
                 * 86400.0
             FROM usage_limits WHERE harness = ?1",
            params![harness.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let Some((text, age)) = row else {
        return Ok(None);
    };

    Ok(Some((
        serde_json::from_str(&text)?,
        age.unwrap_or(f64::MAX),
    )))
}

#[cfg(test)]
#[path = "limits-record-tests.rs"]
mod tests;

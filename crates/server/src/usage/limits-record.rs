use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;
use markhor_contract::usage_limits::{ObservedLimits, UsageLimits};
use rusqlite::{Connection, OptionalExtension, params};

use crate::account::store::stored_account;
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
    whose: (Harness, Option<AccountId>),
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
        harness: whose.0,
        account_id: whose.1,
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
    whose: (Harness, Option<AccountId>),
    observed: ObservedLimits,
) -> Result<bool, OpError> {
    let at = now(conn)?;
    let previous = stored_with_age(conn, whose)?;
    let next = merge_limits(previous.as_ref().map(|(l, _)| l), observed, whose, &at);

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
    let (harness, account): (String, Option<String>) = conn.query_row(
        "SELECT harness, account_id FROM conversations WHERE conversation_id = ?1",
        params![scope.conversation_id.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let whose = (parse_harness(&harness)?, stored_account(account)?);

    record_limits(conn, scope.meta, whose, observed).map(|_| ())
}

/* the Default account's reading lives per agent, an account's per account */
pub fn store_limits(conn: &Connection, limits: &UsageLimits) -> Result<(), OpError> {
    let text = serde_json::to_string(limits)?;

    match limits.account_id {
        None => conn.execute(
            "INSERT INTO usage_limits (harness, limits) VALUES (?1, ?2)
             ON CONFLICT (harness) DO UPDATE SET limits = excluded.limits",
            params![limits.harness.as_str(), text],
        )?,
        Some(account) => conn.execute(
            "INSERT INTO account_limits (account_id, limits) VALUES (?1, ?2)
             ON CONFLICT (account_id) DO UPDATE SET limits = excluded.limits",
            params![account.to_string(), text],
        )?,
    };

    Ok(())
}

pub fn stored_limits(
    conn: &Connection,
    whose: (Harness, Option<AccountId>),
) -> Result<Option<UsageLimits>, OpError> {
    Ok(stored_with_age(conn, whose)?.map(|(limits, _)| limits))
}

fn stored_with_age(
    conn: &Connection,
    (harness, account): (Harness, Option<AccountId>),
) -> Result<Option<(UsageLimits, f64)>, OpError> {
    let age = "(julianday('now') - julianday(json_extract(limits, '$.observed_at'))) * 86400.0";
    let read = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?));
    let row: Option<(String, Option<f64>)> = match account {
        None => conn
            .query_row(
                &format!("SELECT limits, {age} FROM usage_limits WHERE harness = ?1"),
                params![harness.as_str()],
                read,
            )
            .optional()?,
        Some(account) => conn
            .query_row(
                &format!("SELECT limits, {age} FROM account_limits WHERE account_id = ?1"),
                params![account.to_string()],
                read,
            )
            .optional()?,
    };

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

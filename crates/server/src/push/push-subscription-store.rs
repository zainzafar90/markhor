use std::str::FromStr;

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::push::input::PushTarget;

/* bounds fan-out per event */
pub const MAX_SUBSCRIPTIONS: i64 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSubscription {
    pub subscription_id: Uuid,
    pub target: PushTarget,
    pub device_id: Option<String>,
}

/* same endpoint keeps its id; keys may rotate */
pub fn save_subscription(
    conn: &Connection,
    target: &PushTarget,
    device_id: Option<&str>,
) -> Result<Uuid, OpError> {
    let existing: Option<String> = conn
        .query_row(
            "SELECT subscription_id FROM push_subscriptions WHERE endpoint = ?1",
            [&target.endpoint],
            |row| row.get(0),
        )
        .optional()?;

    if let Some(id) = existing {
        conn.execute(
            "UPDATE push_subscriptions SET p256dh = ?1, auth = ?2 WHERE subscription_id = ?3",
            params![target.p256dh, target.auth, id],
        )?;

        save_owner(conn, &id, device_id)?;

        return parse_id(&id);
    }

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM push_subscriptions", [], |row| {
        row.get(0)
    })?;

    if count >= MAX_SUBSCRIPTIONS {
        return Err(OpError::invalid(
            "too many devices have phone notifications on; turn one off first",
        ));
    }

    let id = Uuid::now_v7();

    conn.execute(
        "INSERT INTO push_subscriptions VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id.to_string(),
            target.endpoint,
            target.p256dh,
            target.auth,
            now(conn)?
        ],
    )?;

    save_owner(conn, &id.to_string(), device_id)?;

    Ok(id)
}

fn save_owner(conn: &Connection, id: &str, device_id: Option<&str>) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO push_subscription_owners VALUES (?1, ?2)
         ON CONFLICT (subscription_id) DO UPDATE SET device_id = excluded.device_id",
        params![id, device_id],
    )?;

    Ok(())
}

pub fn remove_subscription(conn: &Connection, id: Uuid) -> Result<bool, OpError> {
    let removed = conn.execute(
        "DELETE FROM push_subscriptions WHERE subscription_id = ?1",
        [id.to_string()],
    )?;

    Ok(removed > 0)
}

/* only if not re-subscribed with new keys meanwhile */
pub fn prune_gone(conn: &Connection, gone: &StoredSubscription) -> Result<bool, OpError> {
    let removed = conn.execute(
        "DELETE FROM push_subscriptions WHERE subscription_id = ?1 AND p256dh = ?2 AND auth = ?3",
        params![
            gone.subscription_id.to_string(),
            gone.target.p256dh,
            gone.target.auth
        ],
    )?;

    Ok(removed > 0)
}

/* a new VAPID key invalidates every subscription */
pub fn clear_subscriptions(conn: &Connection) -> Result<usize, OpError> {
    Ok(conn.execute("DELETE FROM push_subscriptions", [])?)
}

pub fn list_subscriptions(conn: &Connection) -> Result<Vec<StoredSubscription>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT s.subscription_id, endpoint, p256dh, auth, device_id FROM push_subscriptions s
         JOIN push_subscription_owners o ON o.subscription_id = s.subscription_id
         ORDER BY s.subscription_id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            PushTarget {
                endpoint: row.get(1)?,
                p256dh: row.get(2)?,
                auth: row.get(3)?,
            },
            row.get::<_, Option<String>>(4)?,
        ))
    })?;
    let mut subscriptions = Vec::new();

    for row in rows {
        let (id, target, device_id) = row?;

        subscriptions.push(StoredSubscription {
            subscription_id: parse_id(&id)?,
            target,
            device_id,
        });
    }

    Ok(subscriptions)
}

fn parse_id(text: &str) -> Result<Uuid, OpError> {
    Uuid::from_str(text).map_err(|error| {
        OpError::Persistence(format!("stored subscription_id is invalid: {error}"))
    })
}

#[cfg(test)]
#[path = "push-subscription-store-tests.rs"]
mod tests;

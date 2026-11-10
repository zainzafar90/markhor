use std::path::Path;

use rusqlite::{Connection, OpenFlags, params};

use crate::access::device_store::list_devices;
use crate::access::private_file::lock_private_shared;
use crate::op_error::OpError;
use crate::push::store::StoredSubscription;
use crate::store::handle::Store;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE};

pub fn revoke_subscriptions(data_dir: &Path, device: &str) -> Result<usize, String> {
    let path = data_dir.join(DATABASE_FILE);

    if !path.exists() {
        return Ok(0);
    }

    /* restore swaps the file under the exclusive lock */
    let _restore = lock_private_shared(&path)?;
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|error| format!("cannot revoke phone notifications: {error}"))?;

    conn.busy_timeout(BUSY_TIMEOUT)
        .map_err(|error| error.to_string())?;

    let owned: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'push_subscription_owners')",
            [],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    if !owned {
        return Ok(0);
    }

    conn.execute_batch("PRAGMA foreign_keys = ON")
        .map_err(|error| error.to_string())?;
    conn.execute(
        "DELETE FROM push_subscriptions WHERE subscription_id IN
         (SELECT subscription_id FROM push_subscription_owners WHERE device_id = ?1)",
        [device],
    )
    .map_err(|error| format!("cannot revoke phone notifications: {error}"))
}

pub async fn authorized(
    store: &Store,
    data_dir: &Path,
    subscription: &StoredSubscription,
) -> Result<bool, String> {
    let expected = subscription.clone();
    let current = store
        .read(move |conn| matches_current(conn, &expected))
        .await
        .map_err(|error| error.to_string())?;

    if !current {
        return Ok(false);
    }

    let Some(device_id) = &subscription.device_id else {
        return Ok(true);
    };

    Ok(list_devices(data_dir)?
        .iter()
        .any(|device| &device.device_id == device_id))
}

fn matches_current(conn: &Connection, expected: &StoredSubscription) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM push_subscriptions s
         JOIN push_subscription_owners o ON o.subscription_id = s.subscription_id
         WHERE s.subscription_id = ?1 AND p256dh = ?2 AND auth = ?3 AND device_id IS ?4)",
        params![
            expected.subscription_id.to_string(),
            expected.target.p256dh,
            expected.target.auth,
            expected.device_id
        ],
        |row| row.get(0),
    )?)
}

#[cfg(test)]
#[path = "push-device-ownership-tests.rs"]
mod tests;

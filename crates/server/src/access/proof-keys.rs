use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rusqlite::{Connection, OptionalExtension, params};

use crate::access::proof_replay::RecentProofs;
use crate::access::proof_verify::PublicKey;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::sync::poison_lock::lock;

/* loaded once; every bind goes through here */
pub struct DeviceProofs {
    keys: Arc<Mutex<HashMap<String, PublicKey>>>,
    pub recent: RecentProofs,
}

impl DeviceProofs {
    pub async fn load(store: &Store) -> Result<Self, OpError> {
        let keys = store.read(|conn| all_keys(conn)).await?;

        Ok(Self {
            keys: Arc::new(Mutex::new(keys)),
            recent: RecentProofs::default(),
        })
    }

    pub fn key_of(&self, device_id: &str) -> Option<PublicKey> {
        lock(&self.keys).get(device_id).copied()
    }

    /* first key wins; returns the stored one */
    pub async fn bind(
        &self,
        store: &Store,
        device_id: &str,
        key: PublicKey,
        now_unix: u64,
    ) -> Result<PublicKey, OpError> {
        let id = device_id.to_owned();
        let cache = Arc::clone(&self.keys);
        let cached_id = id.clone();

        /* cache follows commit, even on timeout */
        store
            .write_then(
                move |tx| insert_first(tx, &id, &key, now_unix),
                move |stored| {
                    lock(&cache).insert(cached_id, *stored);
                },
            )
            .await
    }
}

fn all_keys(conn: &Connection) -> Result<HashMap<String, PublicKey>, OpError> {
    let mut statement = conn.prepare("SELECT device_id, public_key FROM device_proof_keys")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
    })?;
    let mut keys = HashMap::new();

    for row in rows {
        let (device_id, bytes) = row?;

        keys.insert(device_id, to_key(bytes)?);
    }

    Ok(keys)
}

fn insert_first(
    conn: &Connection,
    device_id: &str,
    key: &PublicKey,
    now_unix: u64,
) -> Result<PublicKey, OpError> {
    let bound_at = i64::try_from(now_unix)
        .map_err(|_| OpError::Persistence("the clock is out of range".to_owned()))?;

    conn.execute(
        "INSERT INTO device_proof_keys (device_id, public_key, bound_at_unix)
         VALUES (?1, ?2, ?3) ON CONFLICT (device_id) DO NOTHING",
        params![device_id, key.as_slice(), bound_at],
    )?;

    let stored = conn
        .query_row(
            "SELECT public_key FROM device_proof_keys WHERE device_id = ?1",
            [device_id],
            |row| row.get::<_, Vec<u8>>(0),
        )
        .optional()?
        .ok_or_else(|| OpError::Persistence("the device key was not stored".to_owned()))?;

    to_key(stored)
}

fn to_key(bytes: Vec<u8>) -> Result<PublicKey, OpError> {
    PublicKey::try_from(bytes)
        .map_err(|_| OpError::Persistence("a stored device key has the wrong length".to_owned()))
}

#[cfg(test)]
#[path = "proof-keys-tests.rs"]
mod tests;

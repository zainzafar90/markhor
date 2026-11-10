use markhor_contract::harness::Harness;
use rusqlite::Connection;

use crate::op_error::OpError;
use crate::process::owned::{Owner, record_owned};

/* one row per process, never replaced */
pub fn record_shared(
    conn: &Connection,
    key: &str,
    process_group: u32,
    start_marker: &str,
) -> Result<(), OpError> {
    record_owned(
        conn,
        process_group,
        start_marker,
        &Owner::Shared(key.to_owned()),
    )
}

/* the key an agent's updater is recorded under */
pub fn update_key(harness: Harness) -> String {
    format!("{} update", harness.as_str())
}

use std::path::PathBuf;

use markhor_contract::ids::AccountId;
use rusqlite::Connection;

use crate::account::store::find;
use crate::op_error::OpError;

/* none: the Default account, spawned as it always was */
pub fn config_dir(
    conn: &Connection,
    account: Option<AccountId>,
) -> Result<Option<PathBuf>, OpError> {
    let Some(id) = account else {
        return Ok(None);
    };

    match find(conn, id)? {
        Some(row) => Ok(Some(PathBuf::from(row.folder))),
        None => Err(OpError::Persistence(format!(
            "the chat's account {id} has no row"
        ))),
    }
}

#[cfg(test)]
#[path = "account-spawn-tests.rs"]
mod tests;

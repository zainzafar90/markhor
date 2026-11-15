use markhor_contract::shelf_setting::{ShelfSetting, ShelveAfter};
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* none: nobody saved a value yet */
pub fn read_shelf_setting(conn: &Connection) -> Result<Option<ShelfSetting>, OpError> {
    let (after, keep): (Option<String>, Option<bool>) = conn.query_row(
        "SELECT shelf_after, shelf_keep_open_prs FROM server_settings WHERE singleton = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let Some(text) = after else {
        return Ok(None);
    };
    let after = ShelveAfter::parse(&text)
        .ok_or_else(|| OpError::Persistence(format!("unknown shelve choice {text}")))?;

    Ok(Some(ShelfSetting {
        after,
        keep_open_prs: keep.unwrap_or(true),
    }))
}

pub fn write_shelf_setting(conn: &Connection, setting: ShelfSetting) -> Result<(), OpError> {
    conn.execute(
        "UPDATE server_settings SET shelf_after = ?1, shelf_keep_open_prs = ?2
         WHERE singleton = 1",
        params![setting.after.as_str(), setting.keep_open_prs],
    )?;

    Ok(())
}

#[cfg(test)]
#[path = "conversation-shelf-setting-tests.rs"]
mod tests;

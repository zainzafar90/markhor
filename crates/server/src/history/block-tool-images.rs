use markhor_contract::attachment::AttachmentRef;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* none stays NULL, like blocks without any */
pub fn set_tool_images(
    conn: &Connection,
    block_id: &str,
    images: &[AttachmentRef],
) -> Result<(), OpError> {
    if images.is_empty() {
        return Ok(());
    }

    conn.execute(
        "UPDATE blocks SET attachments = ?2 WHERE block_id = ?1 AND kind = 'tool'",
        params![block_id, serde_json::to_string(images)?],
    )?;

    Ok(())
}

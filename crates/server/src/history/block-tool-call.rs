use markhor_contract::ids::{BlobId, BlockId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;

pub struct ToolCallFields<'a> {
    pub name: &'a str,
    pub input_preview: &'a str,
    pub input_blob_id: Option<&'a BlobId>,
    pub tool_facts: Option<&'a str>,
}

/* false: the tool has no block yet */
pub fn set_tool_call(
    conn: &Connection,
    block_id: &BlockId,
    call: &ToolCallFields<'_>,
) -> Result<bool, OpError> {
    let updated = conn.execute(
        "UPDATE blocks SET name = ?2, input_preview = ?3, input_blob_id = ?4, tool_facts = ?5
         WHERE block_id = ?1 AND kind = 'tool'",
        params![
            block_id.0,
            call.name,
            call.input_preview,
            call.input_blob_id.map(|id| id.0.as_str()),
            call.tool_facts,
        ],
    )?;

    Ok(updated == 1)
}

pub struct StoredCall {
    pub name: String,
    pub input_preview: String,
    pub input_blob_id: Option<BlobId>,
    pub tool_facts: Option<String>,
}

/* none: no block, or no call yet */
pub fn read_tool_call(
    conn: &Connection,
    block_id: &BlockId,
) -> Result<Option<StoredCall>, OpError> {
    let call = conn
        .query_row(
            "SELECT name, input_preview, input_blob_id, tool_facts FROM blocks
             WHERE block_id = ?1 AND kind = 'tool'",
            params![block_id.0],
            |row| {
                Ok(StoredCall {
                    name: row.get(0)?,
                    input_preview: row.get(1)?,
                    input_blob_id: row.get::<_, Option<String>>(2)?.map(BlobId),
                    tool_facts: row.get(3)?,
                })
            },
        )
        .optional()?;

    Ok(call.filter(|call| !call.name.is_empty()))
}

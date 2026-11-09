use markhor_contract::block::Block;
use markhor_contract::ids::ConversationId;
use rusqlite::params;

use crate::history::block_select::read_blocks;
use crate::op_error::OpError;
use crate::store::handle::Store;

const MAX_BLOCK_ID_LEN: usize = 256;

/* scoped to the chat; another chat's block is not found */
pub async fn read_block(
    store: &Store,
    conversation_id: ConversationId,
    block_id: String,
) -> Result<Block, OpError> {
    if block_id.is_empty() || block_id.len() > MAX_BLOCK_ID_LEN {
        return Err(OpError::invalid("block id must be 1 to 256 characters"));
    }

    store
        .read(move |conn| {
            let found = read_blocks(
                conn,
                "WHERE b.conversation_id = ?1 AND b.block_id = ?2 LIMIT 1",
                params![conversation_id.to_string(), block_id],
            )?;

            found
                .into_iter()
                .next()
                .ok_or_else(|| OpError::not_found("block not found"))
        })
        .await
}

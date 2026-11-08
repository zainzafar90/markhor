use markhor_contract::block::{Block, BlockPage};
use markhor_contract::ids::ConversationId;
use rusqlite::params;

use crate::history::active_run::read_active_run;
use crate::history::block_row::{into_read_block, read_raw};
use crate::history::block_select::{BLOCK_SELECT, QUEUED_BLOCKS_SQL};
use crate::journal::append::to_i64;
use crate::journal::read::journal_head;
use crate::op_error::OpError;
use crate::store::handle::Store;

pub const MAX_PAGE_BLOCKS: u32 = 100;
pub const MAX_PAGE_BYTES: usize = 256 * 1024;
const ENVELOPE_RESERVE: usize = 1024;

/* always returns at least one block */
pub fn fit_page(blocks: Vec<Block>, budget: usize) -> Result<(Vec<Block>, bool), OpError> {
    let total = blocks.len();
    let mut used = 0;
    let mut fitted = Vec::new();

    for block in blocks {
        let size = serde_json::to_vec(&block)?.len() + 1;

        if !fitted.is_empty() && used + size > budget {
            break;
        }

        used += size;
        fitted.push(block);
    }

    let cut = fitted.len() < total;

    Ok((fitted, cut))
}

pub async fn read_block_page(
    store: &Store,
    conversation_id: ConversationId,
    before: Option<u64>,
    limit: Option<u32>,
) -> Result<BlockPage, OpError> {
    let limit = limit.unwrap_or(MAX_PAGE_BLOCKS);

    if limit == 0 || limit > MAX_PAGE_BLOCKS {
        return Err(OpError::invalid("limit must be 1 to 100"));
    }

    let newest = before.is_none();
    let before = to_i64(before.unwrap_or(u64::MAX >> 1))?;
    let meta = store.meta();

    store
        .read(move |conn| {
            let tx = conn.transaction()?;
            let exists: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM conversations WHERE conversation_id = ?1)",
                params![conversation_id.to_string()],
                |row| row.get(0),
            )?;

            if !exists {
                return Err(OpError::not_found("conversation not found"));
            }

            let seq = journal_head(&tx)?;
            let sql = format!(
                "{BLOCK_SELECT} WHERE b.conversation_id = ?1 AND b.ordinal < ?2
                 ORDER BY b.ordinal DESC LIMIT ?3"
            );
            let mut statement = tx.prepare_cached(&sql)?;
            let rows = statement.query_map(
                params![conversation_id.to_string(), before, limit + 1],
                read_raw,
            )?;
            let mut blocks = Vec::new();

            for row in rows {
                blocks.push(into_read_block(&tx, row?)?);
            }

            let more_rows = blocks.len() > limit as usize;

            blocks.truncate(limit as usize);

            let (mut blocks, cut) = fit_page(blocks, MAX_PAGE_BYTES - ENVELOPE_RESERVE)?;
            let next_before = if more_rows || cut {
                blocks.last().map(|block| block.ordinal)
            } else {
                None
            };

            if newest && let Some(oldest) = next_before {
                blocks.extend(queued_below(&tx, conversation_id, oldest)?);
            }

            let active_run = if newest {
                read_active_run(&tx, conversation_id)?
            } else {
                None
            };

            Ok(BlockPage {
                environment_id: meta.environment_id,
                journal_generation: meta.journal_generation,
                seq,
                blocks,
                next_before,
                active_run,
                queue_skip: None,
                import: None,
                todos: None,
            })
        })
        .await
}

/* queued messages stay visible on the newest page */
fn queued_below(
    tx: &rusqlite::Transaction<'_>,
    conversation_id: ConversationId,
    ordinal: u64,
) -> Result<Vec<Block>, OpError> {
    let mut statement = tx.prepare_cached(QUEUED_BLOCKS_SQL)?;
    let rows = statement.query_map(
        params![conversation_id.to_string(), to_i64(ordinal)?],
        read_raw,
    )?;
    let mut blocks = Vec::new();

    for row in rows {
        blocks.push(into_read_block(tx, row?)?);
    }

    Ok(blocks)
}

#[cfg(test)]
#[path = "block-queued-tests.rs"]
mod queued_tests;

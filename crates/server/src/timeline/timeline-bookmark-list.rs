use markhor_contract::bookmark::{BookmarkEntry, BookmarkList};
use markhor_contract::ids::{BlockId, ConversationId};
use rusqlite::params;

use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;
use crate::timeline::preview::preview_line;

/* a palette list, not a history */
const MAX_BOOKMARKS: usize = 200;
const PROMPT_CHARS: usize = 160;

const LIST_SQL: &str = "SELECT b.block_id, b.ordinal, substr(b.text, 1, 1000), m.bookmarked_at
    FROM message_bookmarks m JOIN blocks b ON b.block_id = m.block_id
    WHERE m.conversation_id = ?1 AND b.rewind_id IS NULL
    ORDER BY m.bookmarked_at DESC, b.ordinal DESC LIMIT ?2";

pub async fn list_bookmarks(
    store: &Store,
    conversation_id: ConversationId,
) -> Result<BookmarkList, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            ensure_conversation(conn, conversation_id)?;

            let mut statement = conn.prepare_cached(LIST_SQL)?;
            let rows = statement.query_map(
                params![conversation_id.to_string(), MAX_BOOKMARKS as i64],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, String>(3)?,
                    ))
                },
            )?;
            let mut bookmarks = Vec::new();

            for row in rows {
                let (block_id, ordinal, text, bookmarked_at) = row?;

                bookmarks.push(BookmarkEntry {
                    block_id: BlockId(block_id),
                    ordinal: to_u64(ordinal)?,
                    prompt: preview_line(&text.unwrap_or_default(), PROMPT_CHARS),
                    bookmarked_at,
                });
            }

            Ok(BookmarkList {
                environment_id: meta.environment_id,
                bookmarks,
            })
        })
        .await
}

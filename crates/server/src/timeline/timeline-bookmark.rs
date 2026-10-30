use markhor_contract::bookmark::{BookmarkChange, BookmarkReply};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::journal::append::{append_quiet, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;

const IS_USER_MESSAGE_SQL: &str = "SELECT EXISTS (SELECT 1 FROM blocks
    WHERE conversation_id = ?1 AND block_id = ?2 AND kind = 'user_text')";

const IS_BOOKMARKED_SQL: &str = "SELECT EXISTS (SELECT 1 FROM message_bookmarks
    WHERE conversation_id = ?1 AND block_id = ?2)";

/* the one write; live changes and rebuild both end here */
pub fn store_bookmark(
    conn: &Connection,
    conversation_id: ConversationId,
    block_id: &str,
    bookmarked: bool,
    at: &str,
) -> Result<(), OpError> {
    let chat = conversation_id.to_string();

    if bookmarked {
        conn.execute(
            "INSERT OR IGNORE INTO message_bookmarks (conversation_id, block_id, bookmarked_at)
             VALUES (?1, ?2, ?3)",
            params![chat, block_id, at],
        )?;
    } else {
        conn.execute(
            "DELETE FROM message_bookmarks WHERE conversation_id = ?1 AND block_id = ?2",
            params![chat, block_id],
        )?;
    }

    Ok(())
}

/* the same state again journals nothing; activity stays put */
pub async fn set_bookmark(
    store: &Store,
    conversation_id: ConversationId,
    change: BookmarkChange,
) -> Result<BookmarkReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            let chat = conversation_id.to_string();
            let block = change.block_id.0.as_str();
            let is_message: bool =
                tx.query_row(IS_USER_MESSAGE_SQL, params![chat, block], |row| row.get(0))?;

            if !is_message {
                return Err(OpError::not_found("message not found in this chat"));
            }

            let current: bool =
                tx.query_row(IS_BOOKMARKED_SQL, params![chat, block], |row| row.get(0))?;
            let replayed = current == change.bookmarked;

            if !replayed {
                let at = now(tx)?;

                store_bookmark(tx, conversation_id, block, change.bookmarked, &at)?;
                append_quiet(
                    tx,
                    meta,
                    &at,
                    conversation_id,
                    Event::MessageBookmarked {
                        block_id: change.block_id.clone(),
                        bookmarked: change.bookmarked,
                    },
                )?;
            }

            Ok(BookmarkReply {
                environment_id: meta.environment_id,
                replayed,
                conversation_id,
                block_id: change.block_id,
                bookmarked: change.bookmarked,
            })
        })
        .await
}

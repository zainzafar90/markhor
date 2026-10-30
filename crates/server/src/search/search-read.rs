use markhor_contract::ids::{BlockId, ConversationId};
use markhor_contract::search::{SearchHit, SearchHitKind, SearchResults};
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::search::query::SearchQuery;
use crate::search::snippet::{MATCH_END, MATCH_START, snippet};
use crate::store::handle::Store;

/* newest first: block rowids only grow */
const SEARCH_SQL: &str = "SELECT b.conversation_id, b.block_id, b.ordinal, b.kind,
        highlight(block_search, 0, ?4, ?5)
    FROM block_search JOIN blocks b ON b.rowid = block_search.rowid
    WHERE block_search MATCH ?1 AND (?2 IS NULL OR b.conversation_id = ?2)
      AND b.rewind_id IS NULL
    ORDER BY block_search.rowid DESC LIMIT ?3";

pub async fn search_blocks(store: &Store, query: SearchQuery) -> Result<SearchResults, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            if let Some(id) = query.conversation_id {
                ensure_conversation(conn, id)?;
            }

            Ok(SearchResults {
                environment_id: meta.environment_id,
                hits: find_hits(conn, &query)?,
                query: query.text,
            })
        })
        .await
}

fn find_hits(conn: &Connection, query: &SearchQuery) -> Result<Vec<SearchHit>, OpError> {
    let mut statement = conn.prepare_cached(SEARCH_SQL)?;
    let rows = statement.query_map(
        params![
            query.match_expression,
            query.conversation_id.map(|id| id.to_string()),
            query.limit,
            MATCH_START.to_string(),
            MATCH_END.to_string(),
        ],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        },
    )?;
    let mut hits = Vec::new();

    for row in rows {
        let (conversation_id, block_id, ordinal, kind, highlighted) = row?;

        hits.push(SearchHit {
            conversation_id: ConversationId(parse_uuid(&conversation_id)?),
            block_id: BlockId(block_id),
            ordinal: to_u64(ordinal)?,
            kind: hit_kind(&kind)?,
            snippet: snippet(&highlighted),
        });
    }

    Ok(hits)
}

fn hit_kind(kind: &str) -> Result<SearchHitKind, OpError> {
    match kind {
        "user_text" => Ok(SearchHitKind::UserText),
        "assistant_text" => Ok(SearchHitKind::AssistantText),
        "tool" => Ok(SearchHitKind::Tool),
        other => Err(OpError::Persistence(format!(
            "block kind {other} is indexed but not searchable"
        ))),
    }
}

pub fn ensure_conversation(conn: &Connection, id: ConversationId) -> Result<(), OpError> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM conversations WHERE conversation_id = ?1)",
        params![id.to_string()],
        |row| row.get(0),
    )?;

    if !exists {
        return Err(OpError::not_found("conversation not found"));
    }

    Ok(())
}

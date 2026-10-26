use std::collections::HashMap;

use rusqlite::{Connection, params};
use zenro_contract::block::Block;
use zenro_contract::harness::Harness;
use zenro_contract::ids::ConversationId;

use crate::command::receipt::parse_harness;
use crate::history::block_row::{into_block, read_raw};
use crate::history::block_select::BLOCK_SELECT;
use crate::op_error::OpError;
use crate::share::items::{Facts, Meta};
use crate::store::handle::Store;

/* one read transaction's worth of a chat */
pub struct ChatSource {
    pub title: String,
    pub blocks: Vec<Block>,
    pub facts: Facts,
}

const CHAT_SQL: &str = "SELECT title, harness, default_model, cwd FROM conversations
    WHERE conversation_id = ?1";

const TURNS_SQL: &str = "SELECT command_id, harness, snapshot_model FROM receipts
    WHERE conversation_id = ?1";

pub fn agent_label(harness: Harness) -> &'static str {
    match harness {
        Harness::Claude => "Claude Code",
        Harness::Codex => "Codex",
        Harness::Opencode => "OpenCode",
        Harness::Pi => "Pi",
        Harness::Fake => "Fake agent",
    }
}

fn meta_of(harness: &str, model: String) -> Result<Meta, OpError> {
    Ok(Meta {
        agent: agent_label(parse_harness(harness)?).to_owned(),
        model,
    })
}

fn read_metas(conn: &Connection, chat: &str) -> Result<HashMap<String, Meta>, OpError> {
    let mut statement = conn.prepare_cached(TURNS_SQL)?;
    let mut rows = statement.query(params![chat])?;
    let mut metas = HashMap::new();

    while let Some(row) = rows.next()? {
        let command: String = row.get(0)?;
        let harness: String = row.get(1)?;

        metas.insert(command, meta_of(&harness, row.get(2)?)?);
    }

    Ok(metas)
}

fn read_blocks(conn: &Connection, chat: &str) -> Result<Vec<Block>, OpError> {
    let sql = format!("{BLOCK_SELECT} WHERE b.conversation_id = ?1 ORDER BY b.ordinal");
    let mut statement = conn.prepare_cached(&sql)?;
    let mut rows = statement.query_map(params![chat], read_raw)?;
    let mut blocks = Vec::new();

    for raw in rows.by_ref() {
        blocks.push(into_block(raw?)?);
    }

    Ok(blocks)
}

pub async fn read_chat(store: &Store, id: ConversationId) -> Result<ChatSource, OpError> {
    store
        .read(move |conn| {
            let tx = conn.transaction()?;
            let chat = id.to_string();
            let found = tx.query_row(CHAT_SQL, params![chat], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            });
            let (title, harness, model, cwd) = match found {
                Ok(found) => found,
                Err(rusqlite::Error::QueryReturnedNoRows) => {
                    return Err(OpError::not_found("conversation not found"));
                }
                Err(error) => return Err(error.into()),
            };

            Ok(ChatSource {
                title,
                blocks: read_blocks(&tx, &chat)?,
                facts: Facts {
                    cwd,
                    fallback: meta_of(&harness, model)?,
                    metas: read_metas(&tx, &chat)?,
                },
            })
        })
        .await
}

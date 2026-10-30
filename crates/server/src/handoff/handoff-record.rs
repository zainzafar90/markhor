use markhor_contract::event::Event;
use markhor_contract::handoff::{Handoff, HandoffFacts};
use markhor_contract::ids::{BlobId, BlockId, CommandId, ConversationId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::pending::{StoredPending, decode, encode};
use crate::history::block_write::{BlockRow, insert_block};
use crate::op_error::OpError;
use crate::run::record::RunScope;

pub fn divider_id(scope: &RunScope) -> BlockId {
    BlockId(format!("handoff:{}", scope.command_id))
}

/* the brief text rides in a blob so the divider stays small */
pub fn store_brief(conn: &Connection, chat: ConversationId, text: &str) -> Result<BlobId, OpError> {
    let blob_id = BlobId(uuid::Uuid::now_v7().to_string());

    conn.execute(
        "INSERT INTO blobs (blob_id, conversation_id, content) VALUES (?1, ?2, ?3)",
        params![blob_id.0, chat.to_string(), text],
    )?;

    Ok(blob_id)
}

/* the live write and the rebuild both end here */
pub fn write_divider(
    conn: &Connection,
    owner: &DividerOwner,
    handoff: &Handoff,
) -> Result<(), OpError> {
    let row = BlockRow {
        block_id: handoff.block_id.0.clone(),
        command_id: Some(owner.command_id),
        run_id: Some(owner.run_id),
        kind: "agent_switch",
        text: Some(serde_json::to_string(&handoff.facts)?),
        ..BlockRow::default()
    };

    insert_block(conn, owner.conversation_id, row)?;
    remember_divider(conn, owner.conversation_id, &handoff.block_id)
}

/* the turn the divider belongs to */
pub struct DividerOwner {
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub run_id: RunId,
}

impl DividerOwner {
    pub fn of(scope: &RunScope) -> Self {
        Self {
            conversation_id: scope.conversation_id,
            command_id: scope.command_id,
            run_id: scope.run_id,
        }
    }
}

/* a failed first attempt must not write a second divider */
fn remember_divider(
    conn: &Connection,
    chat: ConversationId,
    block: &BlockId,
) -> Result<(), OpError> {
    let stored: Option<Option<String>> = conn
        .query_row(
            "SELECT pending_switch FROM conversations WHERE conversation_id = ?1",
            params![chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(mut pending) = decode(stored.flatten().as_deref())? else {
        return Ok(());
    };

    pending.divider = Some(block.0.clone());
    save_pending(conn, chat, &pending)
}

fn save_pending(
    conn: &Connection,
    chat: ConversationId,
    pending: &StoredPending,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET pending_switch = ?2 WHERE conversation_id = ?1",
        params![chat.to_string(), encode(Some(pending))?],
    )?;

    Ok(())
}

pub fn journal_handoff(
    conn: &Connection,
    scope: &RunScope,
    at: &str,
    handoff: Handoff,
) -> Result<(), OpError> {
    write_divider(conn, &DividerOwner::of(scope), &handoff)?;

    scope.journal(conn, at, Event::RunHandoff(handoff))
}

/* the divider a failed first attempt already wrote */
pub fn stored_facts(
    conn: &Connection,
    chat: ConversationId,
    block_id: &str,
) -> Result<Option<HandoffFacts>, OpError> {
    let text: Option<Option<String>> = conn
        .query_row(
            "SELECT text FROM blocks WHERE conversation_id = ?1 AND block_id = ?2",
            params![chat.to_string(), block_id],
            |row| row.get(0),
        )
        .optional()?;

    Ok(text
        .flatten()
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?)
}

pub fn read_brief(conn: &Connection, blob: &BlobId) -> Result<String, OpError> {
    let text: Option<String> = conn
        .query_row(
            "SELECT content FROM blobs WHERE blob_id = ?1",
            params![blob.0],
            |row| row.get(0),
        )
        .optional()?;

    text.ok_or_else(|| OpError::Persistence("a stored brief is missing".to_owned()))
}

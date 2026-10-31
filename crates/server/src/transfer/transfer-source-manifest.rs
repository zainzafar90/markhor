use std::collections::BTreeMap;

use base64ct::{Base64, Encoding};
use markhor_contract::attachment::AttachmentRef;
use markhor_contract::ids::{AttachmentId, CommandId, ConversationId};
use markhor_contract::transfer_manifest::{MovedAttachment, MovedQueued, MovedSnooze, MovedTodo};
use rusqlite::{Connection, OptionalExtension, params};

use crate::attachment::link::linked_claimed_by;
use crate::attachment::row::claimed_by;
use crate::command::receipt::parse_uuid;
use crate::history::block_user::stored_attachments;
use crate::op_error::OpError;
use crate::rewind::fork_copy::shown_blocks;
use crate::todo::read::read_todos;

pub struct Manifest {
    pub pinned: bool,
    pub snooze: Option<MovedSnooze>,
    pub bookmarks: Vec<String>,
    pub todos: Vec<MovedTodo>,
    pub queued: Vec<MovedQueued>,
    pub attachments: Vec<MovedAttachment>,
}

fn queued_messages(conn: &Connection, chat: &str) -> Result<Vec<MovedQueued>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT q.command_id, COALESCE(q.edited_text, r.text), r.model
         FROM command_states q JOIN receipts r ON r.command_id = q.command_id
         WHERE q.conversation_id = ?1 AND q.status = 'queued' ORDER BY q.queue_position",
    )?;

    let rows = statement.query_map(params![chat], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;

    let mut queued = Vec::new();

    for row in rows {
        let (command_id, text, model) = row?;
        let command = CommandId(parse_uuid(&command_id)?);
        let mut claimed = claimed_by(conn, command)?;

        claimed.extend(linked_claimed_by(conn, command)?);

        let images_as_files = claimed.iter().any(|row| row.as_file);
        let attachments = claimed.into_iter().map(|row| row.reference).collect();

        queued.push(MovedQueued {
            command_id,
            text,
            model,
            attachments,
            images_as_files,
        });
    }

    Ok(queued)
}

/* refs of the moved messages, then of the queued ones */
fn referenced(
    conn: &Connection,
    chat: &str,
    queued: &[MovedQueued],
) -> Result<Vec<AttachmentRef>, OpError> {
    let sql = format!(
        "SELECT attachments FROM blocks WHERE {} AND attachments IS NOT NULL",
        shown_blocks()
    );

    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map(params![chat, i64::MAX], |row| row.get::<_, String>(0))?;
    let mut refs = Vec::new();

    for json in rows {
        refs.extend(stored_attachments(Some(json?))?);
    }

    refs.extend(
        queued
            .iter()
            .flat_map(|message| message.attachments.clone()),
    );

    Ok(refs)
}

/* the sending command and the thumbnail */
type SentFile = (String, Option<Vec<u8>>);

/* the command that sent it here, and its thumbnail; a chat-group file is linked, not owned */
fn sent_here(conn: &Connection, chat: &str, id: AttachmentId) -> Result<Option<SentFile>, OpError> {
    let owned = conn
        .query_row(
            "SELECT command_id, thumbnail FROM attachments
             WHERE attachment_id = ?1 AND conversation_id = ?2 AND state = 'claimed'
               AND command_id IS NOT NULL",
            params![id.to_string(), chat],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    if owned.is_some() {
        return Ok(owned);
    }

    Ok(conn
        .query_row(
            "SELECT l.command_id, a.thumbnail FROM attachment_links l
             JOIN attachments a ON a.attachment_id = l.attachment_id
             WHERE l.attachment_id = ?1 AND l.conversation_id = ?2 AND l.command_id IS NOT NULL",
            params![id.to_string(), chat],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

fn moved_attachments(
    conn: &Connection,
    chat: &str,
    refs: Vec<AttachmentRef>,
) -> Result<Vec<MovedAttachment>, OpError> {
    let unique: BTreeMap<AttachmentId, AttachmentRef> = refs
        .into_iter()
        .map(|reference| (reference.attachment_id, reference))
        .collect();

    let mut moved = Vec::new();

    for (id, reference) in unique {
        let Some((command, thumbnail)) = sent_here(conn, chat, id)? else {
            tracing::warn!(attachment = %id, "a moved message names an attachment that is gone");

            continue;
        };

        moved.push(MovedAttachment {
            reference,
            thumbnail: thumbnail.map(|bytes| Base64::encode_string(&bytes)),
            source_command: command,
        });
    }

    Ok(moved)
}

pub fn read_manifest(conn: &Connection, chat: ConversationId) -> Result<Manifest, OpError> {
    let id = chat.to_string();

    let (pinned, snoozed, until): (bool, bool, Option<String>) = conn.query_row(
        "SELECT pinned, snooze_after_seq IS NOT NULL, snooze_until FROM conversations
         WHERE conversation_id = ?1",
        params![id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    let mut bookmarks_statement = conn.prepare_cached(
        "SELECT block_id FROM message_bookmarks WHERE conversation_id = ?1
         ORDER BY bookmarked_at, block_id",
    )?;

    let bookmarks = bookmarks_statement
        .query_map(params![id], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;

    let queued = queued_messages(conn, &id)?;
    let refs = referenced(conn, &id, &queued)?;

    let todos = read_todos(conn, chat)?
        .1
        .into_iter()
        .map(|item| MovedTodo {
            text: item.text,
            status: item.status,
        })
        .collect();

    Ok(Manifest {
        pinned,
        snooze: snoozed.then_some(MovedSnooze { until }),
        bookmarks,
        todos,
        queued,
        attachments: moved_attachments(conn, &id, refs)?,
    })
}

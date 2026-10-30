use markhor_contract::ids::{ConversationId, EnvironmentId, ProjectId, TransferId, WorktreeId};
use markhor_contract::transfer_inbox::{BeginInbox, InboxState, InboxStatus};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::command::receipt::parse_uuid;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::transfer::ids::target_chat_id;
use crate::transfer::inbox_blocks::staged_count;

/* the worktree the begin step made on the target */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxFolder {
    pub project_id: ProjectId,
    pub worktree_id: WorktreeId,
    pub path: String,
    pub branch: String,
    pub base_branch: String,
    pub base_commit: String,
}

pub struct Inbox {
    pub conversation_id: ConversationId,
    pub state: InboxState,
    /* absent on a tombstone left by an abort that came first */
    pub begin: Option<BeginInbox>,
    pub folder: Option<InboxFolder>,
}

fn state_text(state: InboxState) -> &'static str {
    match state {
        InboxState::Absent => "absent",
        InboxState::Staged => "staged",
        InboxState::Applied => "applied",
        InboxState::Committed => "committed",
        InboxState::Aborted => "aborted",
    }
}

fn parse_state(text: &str) -> Result<InboxState, OpError> {
    match text {
        "staged" => Ok(InboxState::Staged),
        "applied" => Ok(InboxState::Applied),
        "committed" => Ok(InboxState::Committed),
        "aborted" => Ok(InboxState::Aborted),
        other => Err(OpError::Persistence(format!("unknown inbox state {other}"))),
    }
}

pub fn read_inbox(conn: &Connection, transfer: TransferId) -> Result<Option<Inbox>, OpError> {
    let raw = conn
        .query_row(
            "SELECT conversation_id, state, begin, folder FROM transfer_inbox WHERE transfer_id = ?1",
            params![transfer.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((chat, state, begin, folder)) = raw else {
        return Ok(None);
    };

    Ok(Some(Inbox {
        conversation_id: ConversationId(parse_uuid(&chat)?),
        state: parse_state(&state)?,
        begin: begin.as_deref().map(serde_json::from_str).transpose()?,
        folder: folder.as_deref().map(serde_json::from_str).transpose()?,
    }))
}

pub fn insert_inbox(
    conn: &Connection,
    transfer: TransferId,
    begin: &BeginInbox,
    folder: Option<&InboxFolder>,
) -> Result<(), OpError> {
    let at = now(conn)?;

    conn.execute(
        "INSERT INTO transfer_inbox (transfer_id, conversation_id, state, begin, folder, created_at,
             updated_at)
         VALUES (?1, ?2, 'staged', ?3, ?4, ?5, ?5)",
        params![
            transfer.to_string(),
            begin.conversation_id.to_string(),
            serde_json::to_string(begin)?,
            folder.map(serde_json::to_string).transpose()?,
            at
        ],
    )?;

    Ok(())
}

/* an abort before a begin still stops that begin later */
pub fn tombstone(conn: &Connection, transfer: TransferId) -> Result<(), OpError> {
    let at = now(conn)?;

    conn.execute(
        "INSERT OR IGNORE INTO transfer_inbox (transfer_id, conversation_id, state, created_at,
             updated_at)
         VALUES (?1, ?2, 'aborted', ?3, ?3)",
        params![
            transfer.to_string(),
            target_chat_id(transfer).to_string(),
            at
        ],
    )?;

    Ok(())
}

/* a state moves forward only: committed and aborted are final */
pub fn set_state(
    conn: &Connection,
    transfer: TransferId,
    from: &[InboxState],
    to: InboxState,
) -> Result<bool, OpError> {
    let allowed: Vec<&str> = from.iter().map(|state| state_text(*state)).collect();
    let marks = vec!["?"; allowed.len()].join(", ");
    let sql = format!(
        "UPDATE transfer_inbox SET state = ?1, updated_at = ?2
         WHERE transfer_id = ?3 AND state IN ({marks})"
    );
    let mut values: Vec<String> = vec![state_text(to).to_owned(), now(conn)?, transfer.to_string()];

    values.extend(allowed.iter().map(|text| (*text).to_owned()));

    Ok(conn.execute(&sql, rusqlite::params_from_iter(values))? == 1)
}

pub fn status_of(
    conn: &Connection,
    environment_id: EnvironmentId,
    transfer: TransferId,
) -> Result<InboxStatus, OpError> {
    let inbox = read_inbox(conn, transfer)?;

    Ok(InboxStatus {
        environment_id,
        transfer_id: transfer,
        state: inbox
            .as_ref()
            .map_or(InboxState::Absent, |inbox| inbox.state),
        staged_blocks: staged_count(conn, transfer)?,
        conversation_id: inbox.map(|inbox| inbox.conversation_id),
    })
}

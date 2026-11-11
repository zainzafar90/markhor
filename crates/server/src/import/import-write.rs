use markhor_contract::event::Event;
use markhor_contract::ids::{AccountId, ConversationId, NativeSessionId, ProjectId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::session_import::{
    ImportSession, ImportedBlock, ImportedRole, SessionImported, imported_block_id,
};
use markhor_contract::session_store::SessionTail;
use rusqlite::{Connection, params};

use crate::conversation::create::{DEFAULT_MODEL, Stored, chat_event};
use crate::conversation::new_chat::{NewChat, insert};
use crate::conversation::settings::requested_subagents;
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::store::open::EnvironmentMeta;

use crate::import::owner::claim_session;

pub use crate::import::replay::earlier_import;

/* the whole chat in the caller's transaction */
pub fn write_import(
    conn: &Connection,
    meta: EnvironmentMeta,
    project_id: ProjectId,
    body: &ImportSession,
    tail: SessionTail,
    account: Option<AccountId>,
) -> Result<(), OpError> {
    let project = live_project(conn, project_id)?;
    let at = now(conn)?;

    let create = NewChat::with_id(body.conversation_id);

    let stored = Stored {
        title: tail.title.clone(),
        cwd: project.path,
        default_model: DEFAULT_MODEL.to_owned(),
        harness: body.harness,
        project_id: Some(project_id),
        worktree_id: None,
        subagents: requested_subagents(create.subagents, body.harness),
        acp_agent: None,
        account_id: account,
    };

    insert(conn, meta, &create, &stored, &at)?;
    adopt_native_id(conn, body.conversation_id, &body.native_session_id)?;
    claim_import(conn, body)?;

    let imported = SessionImported {
        harness: body.harness,
        native_session_id: body.native_session_id.clone(),
        source_path: tail.path.display().to_string(),
        total: tail.total,
        shown: tail.messages.len() as u64,
    };

    record_import(conn, body.conversation_id, &imported, &at)?;

    append(
        conn,
        meta,
        &at,
        chat_event(body.conversation_id, Event::ConversationImported(imported)),
    )?;

    for (index, message) in tail.messages.into_iter().enumerate() {
        let block = ImportedBlock {
            block_id: imported_block_id(body.conversation_id, index),
            role: message.role,
            text: message.text,
        };

        insert_imported_block(conn, body.conversation_id, &block)?;

        append(
            conn,
            meta,
            &at,
            chat_event(
                body.conversation_id,
                Event::ConversationMessageImported(block),
            ),
        )?;
    }

    Ok(())
}

/* rival owner means another chat got there first */
fn claim_import(conn: &Connection, body: &ImportSession) -> Result<(), OpError> {
    let rival = claim_session(
        conn,
        body.conversation_id,
        body.harness.as_str(),
        &body.native_session_id.0,
    )?;

    match rival {
        Some(_) => Err(OpError::rejected(
            ErrorCode::ConversationIdConflict,
            "session already belongs to another chat",
        )),
        None => Ok(()),
    }
}

/* first send resumes this id, never a new */
pub fn adopt_native_id(
    conn: &Connection,
    conversation_id: ConversationId,
    native: &NativeSessionId,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET native_session_id = ?2, resume_session_id = ?2
         WHERE conversation_id = ?1",
        params![conversation_id.to_string(), native.0],
    )?;

    Ok(())
}

pub fn record_import(
    conn: &Connection,
    conversation_id: ConversationId,
    imported: &SessionImported,
    at: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO imported_sessions (conversation_id, harness, native_session_id, source_path,
             total, shown, imported_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            conversation_id.to_string(),
            imported.harness.as_str(),
            imported.native_session_id.0,
            imported.source_path,
            imported.total,
            imported.shown,
            at
        ],
    )?;

    Ok(())
}

pub fn insert_imported_block(
    conn: &Connection,
    conversation_id: ConversationId,
    block: &ImportedBlock,
) -> Result<(), OpError> {
    let kind = match block.role {
        ImportedRole::User => "user_text",
        ImportedRole::Assistant => "assistant_text",
    };

    let row = BlockRow {
        block_id: block.block_id.0.clone(),
        kind,
        text: Some(block.text.clone()),
        ..BlockRow::default()
    };

    insert_block(conn, conversation_id, row)
}

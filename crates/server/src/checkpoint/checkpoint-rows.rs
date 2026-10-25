use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::checkpoint::{CheckpointFacts, CheckpointKind, FileChange};
use zenro_contract::event::Event;
use zenro_contract::ids::{CommandId, ConversationId, ProjectId, RunId};

use crate::checkpoint::prune_rows::{KEEP_TURNS, drop_old_turns};
use crate::checkpoint::untracked::Skipped;
use crate::command::receipt::parse_uuid;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::store::open::EnvironmentMeta;

/* whose checkpoint it is, and where its event is journaled */
#[derive(Clone, Copy)]
pub struct Subject {
    pub meta: EnvironmentMeta,
    pub conversation_id: ConversationId,
    pub run_id: RunId,
    pub command_id: Option<CommandId>,
}

impl From<&RunScope> for Subject {
    fn from(scope: &RunScope) -> Self {
        Self {
            meta: scope.meta,
            conversation_id: scope.conversation_id,
            run_id: scope.run_id,
            command_id: Some(scope.command_id),
        }
    }
}

pub struct NewCheckpoint {
    pub scope_cwd: Option<String>,
    pub subject: Subject,
    pub facts: CheckpointFacts,
    pub files: Vec<FileChange>,
    pub skips: Vec<Skipped>,
}

/* one transaction: rows, then the event every device sees */
pub fn insert_checkpoint(conn: &Connection, new: NewCheckpoint) -> Result<(), OpError> {
    let at = now(conn)?;
    let subject = new.subject;
    let (chat, run) = (
        subject.conversation_id.to_string(),
        subject.run_id.to_string(),
    );
    let facts = &new.facts;
    let kind = enum_text(&facts.kind)?;

    conn.execute(
        "INSERT INTO checkpoints (conversation_id, run_id, kind, status, reason, tree_id, head,
            skipped, files, added, deleted, standin, captured_at, scope_cwd)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            chat,
            run,
            kind,
            enum_text(&facts.status)?,
            facts.reason.map(|reason| enum_text(&reason)).transpose()?,
            facts.tree_id,
            facts.head,
            facts.skipped,
            facts.files,
            facts.added,
            facts.deleted,
            facts.standin,
            at,
            new.scope_cwd
        ],
    )?;

    let mut file = conn.prepare_cached(
        "INSERT INTO checkpoint_files (run_id, conversation_id, path, kind, from_path, added, deleted)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;

    for change in &new.files {
        file.execute(params![
            run,
            chat,
            change.path,
            enum_text(&change.kind)?,
            change.from,
            change.added,
            change.deleted
        ])?;
    }

    let mut skip = conn.prepare_cached(
        "INSERT OR IGNORE INTO checkpoint_skips (run_id, kind, conversation_id, path, why)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;

    for skipped in &new.skips {
        skip.execute(params![run, kind, chat, skipped.path, skipped.why.as_str()])?;
    }

    if new.facts.kind == CheckpointKind::End {
        drop_old_turns(conn, subject.conversation_id, KEEP_TURNS)?;
    }

    append(
        conn,
        subject.meta,
        &at,
        NewEvent {
            conversation_id: subject.conversation_id,
            run_id: Some(subject.run_id),
            command_id: subject.command_id,
            event: Event::CheckpointCaptured(new.facts),
        },
    )?;

    Ok(())
}

fn enum_text<T: serde::Serialize>(value: &T) -> Result<String, OpError> {
    match serde_json::to_value(value)? {
        serde_json::Value::String(text) => Ok(text),
        other => Err(OpError::Persistence(format!("enum stored as {other}"))),
    }
}

pub fn chat_project(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Option<ProjectId>, OpError> {
    let project: Option<Option<String>> = conn
        .query_row(
            "SELECT project_id FROM conversations WHERE conversation_id = ?1",
            [conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    project
        .flatten()
        .map(|id| Ok(ProjectId(parse_uuid(&id)?)))
        .transpose()
}

/* the last turn of this chat that saved a start but never an end */
pub fn unfinished_start(
    conn: &Connection,
    conversation_id: ConversationId,
    except: RunId,
) -> Result<Option<(RunId, String)>, OpError> {
    let found: Option<(String, String)> = conn
        .query_row(
            "SELECT s.run_id, s.tree_id FROM checkpoints s
             WHERE s.conversation_id = ?1 AND s.kind = 'start' AND s.run_id <> ?2
               AND s.tree_id IS NOT NULL AND s.status IN ('ready', 'partial')
               AND NOT EXISTS (SELECT 1 FROM checkpoints e WHERE e.run_id = s.run_id AND e.kind = 'end')
             ORDER BY s.checkpoint_id DESC LIMIT 1",
            params![conversation_id.to_string(), except.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    found
        .map(|(run, tree)| Ok((RunId(parse_uuid(&run)?), tree)))
        .transpose()
}

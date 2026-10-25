use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{ConversationId, EnvironmentId, ProjectId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::Worktree;

use crate::command::receipt::parse_uuid;
use crate::dispatch::folder_locks::{FolderGuard, FolderLocks};
use crate::dispatch::folder_run_active::run_active_in_folder;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::row::live_worktree_of;

/* past the 120 s step a holder may need */
const LOCK_WAIT: Duration = Duration::from_secs(130);

/* what every git action needs from the server */
#[derive(Clone, Copy)]
pub struct GitCtx<'a> {
    pub store: &'a Store,
    pub locks: &'a Arc<FolderLocks>,
}

impl GitCtx<'_> {
    pub fn env(&self) -> EnvironmentId {
        self.store.meta().environment_id
    }

    /* the chat, with its folder held and no run active */
    pub async fn begin(&self, id: ConversationId) -> Result<(Chat, FolderGuard), OpError> {
        let chat = load_chat(self.store, id).await?;
        let guard = lock_folder(self.store, self.locks, &chat).await?;

        Ok((chat, guard))
    }
}

pub struct Chat {
    pub id: ConversationId,
    pub title: String,
    pub project: PathBuf,
    pub project_id: ProjectId,
    /* the folder runs and the queue key on */
    pub cwd: String,
    pub worktree: Option<Worktree>,
}

impl Chat {
    /* the worktree's folder, else the project's */
    pub fn folder(&self) -> PathBuf {
        match &self.worktree {
            Some(worktree) => PathBuf::from(&worktree.path),
            None => self.project.clone(),
        }
    }
}

pub async fn load_chat(store: &Store, id: ConversationId) -> Result<Chat, OpError> {
    store.read(move |conn| read_chat(conn, id)).await
}

/* holds the folder against the queue, then checks no run is active */
pub async fn lock_folder(
    store: &Store,
    locks: &Arc<FolderLocks>,
    chat: &Chat,
) -> Result<FolderGuard, OpError> {
    let Some(guard) = locks.acquire(&chat.cwd, LOCK_WAIT).await else {
        return Err(OpError::rejected(
            ErrorCode::GitBusy,
            "another git action is still running in this folder",
        ));
    };
    let cwd = chat.cwd.clone();

    if store
        .read(move |conn| run_active_in_folder(conn, &cwd))
        .await?
    {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "wait for the run to finish",
        ));
    }

    Ok(guard)
}

fn read_chat(conn: &Connection, id: ConversationId) -> Result<Chat, OpError> {
    let row: Option<(String, String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT c.title, c.cwd, c.project_id, p.path
             FROM conversations c LEFT JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((title, cwd, project_id, project)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };
    let (Some(project_id), Some(project)) = (project_id, project) else {
        return Err(OpError::invalid("git actions need a chat in a project"));
    };

    Ok(Chat {
        id,
        title,
        project: PathBuf::from(project),
        project_id: ProjectId(parse_uuid(&project_id)?),
        cwd,
        worktree: live_worktree_of(conn, id)?,
    })
}

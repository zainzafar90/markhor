use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, EnvironmentId, ProjectId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{Worktree, WorktreeKind, WorktreeState};
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::dispatch::folder_locks::{FolderGuard, FolderLocks};
use crate::dispatch::folder_run_active::run_or_warm_sharing_identity;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;
use crate::worktree::row::select_worktrees;

/* exceeds the 120 s step a holder needs */
const LOCK_WAIT: Duration = Duration::from_secs(130);

/* what every git action needs from the server */
#[derive(Clone, Copy)]
pub struct GitCtx<'a> {
    pub store: &'a Store,
    pub locks: &'a Arc<FolderLocks>,
    pub warm: &'a Arc<WarmChats>,
}

impl GitCtx<'_> {
    pub fn env(&self) -> EnvironmentId {
        self.store.meta().environment_id
    }

    /* returns with folder held, no run active */
    pub async fn begin(&self, id: ConversationId) -> Result<(Chat, FolderGuard), OpError> {
        let chat = load_chat(self.store, id).await?;
        let guard = lock_folder(self, &chat).await?;
        let chat = load_chat(self.store, id).await?;

        Ok((chat, guard))
    }
}

pub struct Chat {
    pub id: ConversationId,
    pub title: String,
    pub project: PathBuf,
    pub project_id: ProjectId,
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

/* holds folder against queue, then checks no run */
pub async fn lock_folder(ctx: &GitCtx<'_>, chat: &Chat) -> Result<FolderGuard, OpError> {
    let folder = chat.folder().to_string_lossy().into_owned();
    let guard = ctx
        .locks
        .acquire_for_queue(&folder, LOCK_WAIT, || {
            OpError::rejected(
                ErrorCode::GitBusy,
                "another git action is still running in this folder",
            )
        })
        .await?;

    require_idle(ctx, &guard).await?;

    Ok(guard)
}

/* project and worktree overlap, so they lock together */
pub async fn lock_with_project(ctx: &GitCtx<'_>, chat: &Chat) -> Result<Vec<FolderGuard>, OpError> {
    let (project, worktree) = (
        chat.project.to_string_lossy().into_owned(),
        chat.folder().to_string_lossy().into_owned(),
    );
    let guards = ctx
        .locks
        .acquire_many_or_busy(&[&project, &worktree], LOCK_WAIT)
        .await?;

    for guard in &guards {
        require_idle(ctx, guard).await?;
    }

    Ok(guards)
}

async fn require_idle(ctx: &GitCtx<'_>, guard: &FolderGuard) -> Result<(), OpError> {
    ctx.warm.quiesce_folder(guard).await?;

    let identity = guard.folder().to_path_buf();

    if ctx
        .store
        .read(move |conn| run_or_warm_sharing_identity(conn, &identity))
        .await?
    {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "wait for the run to finish",
        ));
    }

    Ok(())
}

fn read_chat(conn: &Connection, id: ConversationId) -> Result<Chat, OpError> {
    crate::worktree::move_state::require_settled(conn, id)?;

    let row: Option<(String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT c.title, c.project_id, p.path
             FROM conversations c LEFT JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((title, project_id, project)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };
    let (Some(project_id), Some(project)) = (project_id, project) else {
        return Err(OpError::invalid("git actions need a chat in a project"));
    };
    let worktree = select_worktrees(conn, "conversation_id = ?1", &id.to_string())?
        .into_iter()
        .next();

    if worktree
        .as_ref()
        .is_some_and(|row| row.kind == WorktreeKind::Folder && row.state == WorktreeState::Removed)
    {
        return Err(OpError::invalid("this chat's worktree was removed"));
    }

    Ok(Chat {
        id,
        title,
        project: PathBuf::from(project),
        project_id: ProjectId(parse_uuid(&project_id)?),
        worktree: worktree.filter(|row| row.state != WorktreeState::Removed),
    })
}

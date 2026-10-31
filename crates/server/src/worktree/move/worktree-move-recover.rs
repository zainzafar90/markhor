use std::path::Path;
use std::time::Duration;

use markhor_contract::ids::ConversationId;
use rusqlite::{OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::move_state::{finish, forget};

struct Pending {
    chat: ConversationId,
    previous_cwd: String,
    cwd: String,
}

pub async fn recover_pending(ctx: &WorktreeCtx) -> Result<(), OpError> {
    let pending = ctx
        .store
        .read(|conn| {
            let mut query = conn
                .prepare("SELECT conversation_id, previous_cwd, cwd FROM pending_worktree_moves")?;

            let rows = query.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;

            let mut pending = Vec::new();

            for row in rows {
                let (chat, previous_cwd, cwd) = row?;

                pending.push(Pending {
                    chat: ConversationId(parse_uuid(&chat)?),
                    previous_cwd,
                    cwd,
                });
            }

            Ok(pending)
        })
        .await?;

    for pending in pending {
        recover_one(ctx, pending).await?;
    }

    Ok(())
}

async fn recover_one(ctx: &WorktreeCtx, pending: Pending) -> Result<(), OpError> {
    let wait = Duration::from_secs(30);
    let _project = ctx.folders.acquire_or_busy(&pending.cwd, wait).await?;

    let _source = if Path::new(&pending.previous_cwd).starts_with(&pending.cwd) {
        None
    } else {
        Some(
            ctx.folders
                .acquire_or_busy(&pending.previous_cwd, wait)
                .await?,
        )
    };

    let (chat, previous_cwd, cwd) = (
        pending.chat,
        pending.previous_cwd.clone(),
        pending.cwd.clone(),
    );

    let current = ctx
        .store
        .read(move |conn| {
            Ok(conn
                .query_row(
                    "SELECT transferred FROM pending_worktree_moves
             WHERE conversation_id = ?1 AND previous_cwd = ?2 AND cwd = ?3",
                    params![chat.to_string(), previous_cwd, cwd],
                    |row| row.get::<_, bool>(0),
                )
                .optional()?)
        })
        .await?;

    let Some(transferred) = current else {
        return Ok(());
    };

    let exists = Path::new(&pending.previous_cwd)
        .try_exists()
        .map_err(|error| OpError::Persistence(format!("inspect pending move folder: {error}")))?;

    let meta = ctx.store.meta();

    if exists && !transferred {
        tracing::warn!(conversation_id = %pending.chat, "unfinished folder transfer kept source and partial target edits");

        return ctx.store.write(move |tx| forget(tx, pending.chat)).await;
    }

    if !transferred {
        return Err(OpError::Persistence(
            "pending move source vanished before transfer completed".into(),
        ));
    }

    if exists {
        tracing::warn!(conversation_id = %pending.chat, "folder move recovered; source remnants preserved for reconciliation");
    }

    ctx.store
        .write(move |tx| finish(tx, meta, pending.chat))
        .await
}

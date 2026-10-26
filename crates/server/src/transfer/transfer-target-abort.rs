use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{OptionalExtension, params};
use zenro_contract::ids::TransferId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::transfer_inbox::{InboxState, InboxStatus};

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::inbox::{InboxFolder, read_inbox, set_state, status_of, tombstone};
use crate::transfer::inbox_blocks::clear_rows;
use crate::transfer::source_lock::remove_transfer_dir;
use crate::transfer::target_worktree::drop_worktree;

const FOLDER_WAIT: Duration = Duration::from_secs(30);

async fn project_path(app: &App, folder: &InboxFolder) -> Result<Option<PathBuf>, OpError> {
    let id = folder.project_id.to_string();
    let path: Option<String> = app
        .store
        .read(move |conn| {
            Ok(conn
                .query_row(
                    "SELECT path FROM projects WHERE project_id = ?1",
                    params![id],
                    |row| row.get(0),
                )
                .optional()?)
        })
        .await?;

    Ok(path.map(PathBuf::from))
}

/* the hidden chat never appears, and the worktree and branch it made go away */
pub async fn abort_inbox(app: &App, tid: TransferId) -> Result<InboxStatus, OpError> {
    let env = app.environment_id();
    let inbox = app
        .store
        .write(move |tx| {
            let Some(inbox) = read_inbox(tx, tid)? else {
                tombstone(tx, tid)?;

                return read_inbox(tx, tid);
            };

            if inbox.state == InboxState::Committed {
                return Err(OpError::rejected(
                    ErrorCode::TransferIdConflict,
                    "this move already committed here",
                ));
            }

            set_state(
                tx,
                tid,
                &[InboxState::Staged, InboxState::Applied],
                InboxState::Aborted,
            )?;
            clear_rows(tx, tid)?;

            read_inbox(tx, tid)
        })
        .await?;

    if let Some(folder) = inbox.and_then(|inbox| inbox.folder)
        && let Some(project) = project_path(app, &folder).await?
    {
        let _held = app
            .folder_locks
            .acquire_or_busy(&project.to_string_lossy(), FOLDER_WAIT)
            .await?;

        drop_worktree(&project, &folder.path, &folder.branch).await?;
    }

    remove_transfer_dir(&app.data_dir, tid).await?;

    app.store.read(move |conn| status_of(conn, env, tid)).await
}

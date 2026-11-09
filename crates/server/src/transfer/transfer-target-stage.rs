use std::path::Path;

use markhor_contract::ids::TransferId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer_inbox::{BeginInbox, InboxState, InboxStatus, StageBlocks};

use crate::op_error::OpError;
const APPLY_WAIT: std::time::Duration = std::time::Duration::from_secs(60);
use crate::server_app::App;
use crate::transfer::file_hash::{require_hash, sha256_bytes};
use crate::transfer::files::{FileName, staged_path, write_at};
use crate::transfer::hub_guard::durable_write;
use crate::transfer::inbox::{Inbox, read_inbox, set_state, status_of};
use crate::transfer::inbox_blocks::stage_rows;
use markhor_adapter_fake::Point;

use crate::transfer::patch_apply::apply_sealed;
use crate::transfer::source_lock::transfer_dir;
use crate::transfer::validate::validate_page;

/* steps run only while inbox awaits data */
async fn open_inbox(app: &App, tid: TransferId) -> Result<Inbox, OpError> {
    let inbox = app
        .store
        .read(move |conn| read_inbox(conn, tid))
        .await?
        .ok_or_else(|| OpError::not_found("this move has not begun here"))?;

    match inbox.state {
        InboxState::Staged => Ok(inbox),
        _ => Err(OpError::rejected(
            ErrorCode::TransferIdConflict,
            "this move no longer takes data",
        )),
    }
}

pub async fn stage_blocks(
    app: &App,
    tid: TransferId,
    stage: StageBlocks,
) -> Result<InboxStatus, OpError> {
    validate_page(stage.first, &stage.blocks)?;
    open_inbox(app, tid).await?;

    let env = app.environment_id();

    durable_write(app, move |tx| {
        stage_rows(tx, tid, stage.first, &stage.blocks)?;

        status_of(tx, env, tid)
    })
    .await
}

/* bytes the manifest promised for this file */
fn declared_size(begin: &BeginInbox, name: FileName) -> Option<u64> {
    match name {
        FileName::Patch => begin.locked.facts.folder.as_ref().map(|f| f.patch_bytes),
        FileName::Attachment(id) => begin
            .locked
            .attachments
            .iter()
            .find(|file| file.reference.attachment_id == id)
            .map(|file| file.reference.size),
    }
}

fn folder_hash(begin: &BeginInbox) -> Option<&str> {
    begin
        .locked
        .facts
        .folder
        .as_ref()
        .and_then(|folder| folder.patch_sha256.as_deref())
}

pub async fn put_file(
    app: &App,
    tid: TransferId,
    name: FileName,
    offset: u64,
    bytes: Vec<u8>,
) -> Result<(), OpError> {
    let inbox = open_inbox(app, tid).await?;
    let begin = inbox
        .begin
        .ok_or_else(|| OpError::not_found("this move has not begun here"))?;
    let size = declared_size(&begin, name)
        .filter(|size| *size > 0)
        .ok_or_else(|| OpError::invalid("the manifest has no such file"))?;

    if offset.saturating_add(bytes.len() as u64) > size {
        return Err(OpError::invalid(
            "the chunk runs past the file's declared size",
        ));
    }

    /* patch staged under the apply lock, then rechecked */
    let held = match (name, &inbox.folder) {
        (FileName::Patch, Some(folder)) => Some(
            app.folder_locks
                .acquire_or_busy(&folder.path, APPLY_WAIT)
                .await?,
        ),
        _ => None,
    };

    if held.is_some() {
        open_inbox(app, tid).await?;
    }

    write_at(staged_path(&app.data_dir, tid, name), offset, bytes).await
}

pub async fn staged_size(path: &Path) -> Result<u64, OpError> {
    tokio::fs::metadata(path)
        .await
        .map(|meta| meta.len())
        .map_err(|error| OpError::Persistence(format!("staged file: {error}")))
}

enum Take {
    Done(InboxStatus),
    Staged(Box<Inbox>),
}

/* inbox awaiting data, else its current status */
async fn take_staged(app: &App, tid: TransferId) -> Result<Take, OpError> {
    let env = app.environment_id();
    let inbox = app
        .store
        .read(move |conn| read_inbox(conn, tid))
        .await?
        .ok_or_else(|| OpError::not_found("this move has not begun here"))?;

    match inbox.state {
        InboxState::Applied | InboxState::Committed => {
            let status = app
                .store
                .read(move |conn| status_of(conn, env, tid))
                .await?;

            Ok(Take::Done(status))
        }
        InboxState::Staged => Ok(Take::Staged(Box::new(inbox))),
        _ => Err(OpError::rejected(
            ErrorCode::TransferIdConflict,
            "this move no longer takes data",
        )),
    }
}

/* patch lands in new worktree or move fails */
pub async fn apply_inbox(app: &App, tid: TransferId) -> Result<InboxStatus, OpError> {
    let env = app.environment_id();
    let Take::Staged(first) = take_staged(app, tid).await? else {
        return app.store.read(move |conn| status_of(conn, env, tid)).await;
    };

    /* one apply at once; second finds it applied */
    let _held = match &first.folder {
        Some(folder) => Some(
            app.folder_locks
                .acquire_or_busy(&folder.path, APPLY_WAIT)
                .await?,
        ),
        None => None,
    };
    let inbox = match take_staged(app, tid).await? {
        Take::Staged(inbox) => *inbox,
        Take::Done(status) => return Ok(status),
    };
    let begin = inbox
        .begin
        .ok_or_else(|| OpError::not_found("this move has not begun here"))?;
    let wanted = declared_size(&begin, FileName::Patch).unwrap_or(0);

    if let (true, Some(folder)) = (wanted > 0, &inbox.folder) {
        let path = staged_path(&app.data_dir, tid, FileName::Patch);
        let sealed = tokio::fs::read(&path).await.unwrap_or_default();

        if sealed.len() as u64 != wanted {
            return Err(OpError::invalid("the patch did not arrive whole"));
        }

        let wanted_hash = folder_hash(&begin);

        require_hash(&sha256_bytes(&sealed), wanted_hash, "the patch")?;

        let scratch = transfer_dir(&app.data_dir, tid).join("apply-git");

        app.barriers.reach(Point::AfterPatchSeal).await;

        apply_sealed(Path::new(&folder.path), &scratch, sealed).await?;
    }

    durable_write(app, move |tx| {
        if !set_state(tx, tid, &[InboxState::Staged], InboxState::Applied)? {
            return Err(OpError::rejected(
                ErrorCode::TransferIdConflict,
                "this move was settled by another request",
            ));
        }

        status_of(tx, env, tid)
    })
    .await
}

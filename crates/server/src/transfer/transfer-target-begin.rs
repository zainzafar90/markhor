use std::time::Duration;

use rusqlite::params;
use zenro_adapter_fake::Point;
use zenro_contract::attachment::NewAttachment;
use zenro_contract::ids::{TransferId, WorktreeId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::transfer_inbox::{BeginInbox, InboxState, InboxStatus};
use zenro_contract::transfer_manifest::MovedAttachment;
use zenro_contract::transfer_steps::{
    FolderFacts, MAX_ATTACHMENT_BYTES, MAX_PATCH_BYTES, MAX_PATCH_FILES, TargetQuery,
};

use crate::adapter_select::Adapters;
use crate::attachment::input::validate_new;
use crate::conversation::controls::valid_effort;
use crate::conversation::settings::valid_model_name;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::ids::target_chat_id;
use crate::transfer::inbox::{InboxFolder, insert_inbox, read_inbox, status_of};
use crate::transfer::target_plan::{Matched, plan_target};
use crate::transfer::target_worktree::make_worktree;

const FOLDER_WAIT: Duration = Duration::from_secs(30);

pub fn moved_as_new(file: &MovedAttachment) -> NewAttachment {
    let reference = &file.reference;

    NewAttachment {
        attachment_id: reference.attachment_id,
        name: reference.name.clone(),
        mime: reference.mime.clone(),
        kind: reference.kind,
        size: reference.size,
        width: reference.width,
        height: reference.height,
        thumbnail: file.thumbnail.clone(),
    }
}

/* untrusted until proven: the sender is a peer, not this code */
pub fn validate_begin(
    adapters: &Adapters,
    tid: TransferId,
    begin: &BeginInbox,
) -> Result<(), OpError> {
    let facts = &begin.locked.facts;

    if begin.conversation_id != target_chat_id(tid) {
        return Err(OpError::invalid("the new chat id is not this move's"));
    }

    if begin.source_name.is_empty() || begin.source_name.chars().count() > 64 {
        return Err(OpError::invalid("the source name is not valid"));
    }

    valid_model_name(&facts.settings.model)?;
    valid_effort(&facts.settings.effort)?;

    let mut bytes = 0_u64;

    for file in &begin.locked.attachments {
        validate_new(&moved_as_new(file))?;
        bytes += file.reference.size;
    }

    if bytes > MAX_ATTACHMENT_BYTES {
        return Err(OpError::rejected(
            ErrorCode::MoveRefused,
            "The attachments are over 200 MiB",
        ));
    }

    if let Some(folder) = &facts.folder {
        validate_patch(folder)?;
    }

    if adapters.get(facts.harness).is_none() {
        return Err(OpError::rejected(
            ErrorCode::MoveRefused,
            "The agent is not enabled there",
        ));
    }

    Ok(())
}

/* the sender's numbers are claims; the receiver holds its own limits */
fn validate_patch(folder: &FolderFacts) -> Result<(), OpError> {
    if folder.patch_bytes > MAX_PATCH_BYTES || folder.uncommitted_files > MAX_PATCH_FILES {
        return Err(OpError::rejected(
            ErrorCode::MoveRefused,
            "The uncommitted changes are over 50 MiB or 5,000 files",
        ));
    }

    Ok(())
}

async fn chat_exists(app: &App, begin: &BeginInbox) -> Result<bool, OpError> {
    let chat = begin.conversation_id.to_string();

    app.store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM conversations WHERE conversation_id = ?1)",
                params![chat],
                |row| row.get(0),
            )?)
        })
        .await
}

/* the project, the branch and a new worktree; a resend finds them again */
async fn prepare_folder(app: &App, begin: &BeginInbox) -> Result<Option<InboxFolder>, OpError> {
    let facts = &begin.locked.facts;
    let Some(folder) = &facts.folder else {
        return Ok(None);
    };
    let query = TargetQuery {
        harness: facts.harness,
        acp_agent: facts.acp_agent.clone(),
        folder: Some(folder.clone()),
    };
    let (target, matched) = plan_target(app, &query).await?;

    if !target.refusals.is_empty() {
        let why: Vec<&str> = target.refusals.iter().map(|r| r.message.as_str()).collect();

        return Err(OpError::rejected(ErrorCode::MoveRefused, why.join("; ")));
    }

    let Some(Matched {
        project,
        path,
        remote,
    }) = matched
    else {
        return Err(OpError::rejected(
            ErrorCode::MoveRefused,
            "Add this repo there first",
        ));
    };
    let found = Matched {
        project: project.clone(),
        path,
        remote,
    };
    let _held = app
        .folder_locks
        .acquire_or_busy(&found.path.to_string_lossy(), FOLDER_WAIT)
        .await?;
    let made = make_worktree(&found, begin.conversation_id, folder).await?;

    Ok(Some(InboxFolder {
        project_id: project.project_id,
        worktree_id: WorktreeId::new_v7(),
        path: made.path,
        branch: made.branch,
        base_branch: folder.base_branch.clone(),
        base_commit: folder.base_commit.clone(),
    }))
}

pub async fn begin_inbox(
    app: &App,
    tid: TransferId,
    begin: BeginInbox,
) -> Result<InboxStatus, OpError> {
    validate_begin(&app.submit.adapters, tid, &begin)?;

    let env = app.environment_id();
    let earlier = app.store.read(move |conn| read_inbox(conn, tid)).await?;

    match earlier.map(|inbox| inbox.state) {
        Some(InboxState::Aborted) => {
            return Err(OpError::rejected(
                ErrorCode::TransferIdConflict,
                "this move was cancelled",
            ));
        }
        Some(_) => return app.store.read(move |conn| status_of(conn, env, tid)).await,
        None => {}
    }

    if chat_exists(app, &begin).await? {
        return Err(OpError::rejected(
            ErrorCode::ConversationIdConflict,
            "the new chat id is already a chat",
        ));
    }

    let folder = prepare_folder(app, &begin).await?;

    let status = app
        .store
        .write(move |tx| {
            if read_inbox(tx, tid)?.is_none() {
                insert_inbox(tx, tid, &begin, folder.as_ref())?;
            }

            status_of(tx, env, tid)
        })
        .await?;

    app.barriers.reach(Point::AfterTransferBegin).await;

    Ok(status)
}

#[cfg(test)]
#[path = "transfer-target-begin-tests.rs"]
mod tests;

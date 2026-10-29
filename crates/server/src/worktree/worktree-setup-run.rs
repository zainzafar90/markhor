use std::path::Path;

use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::WorktreeKind;
use zenro_contract::worktree_setup::{StageStatus, WorktreeSetup};

use crate::conversation::folder::chat_folder;
use crate::op_error::OpError;
use crate::scripts::runner::ScriptRunner;
use crate::scripts::start::begin_setup;
use crate::store::handle::Store;
use crate::worktree::config::env_copy_of;
use crate::worktree::env_copy::copy_env_files;
use crate::worktree::row::live_worktree_of;
use crate::worktree::setup_steps::{load_setup, save_copy};

pub async fn read_setup(
    store: &Store,
    conversation: ConversationId,
) -> Result<WorktreeSetup, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            chat_folder(conn, conversation)?;

            load_setup(conn, meta, conversation)
        })
        .await
}

/* the stage list updates when the stopped script ends */
pub async fn cancel_setup(
    store: &Store,
    runner: &ScriptRunner,
    conversation: ConversationId,
) -> Result<WorktreeSetup, OpError> {
    let setup = read_setup(store, conversation).await?;
    let running = setup
        .steps
        .iter()
        .any(|step| step.status == StageStatus::Running);

    match (setup.run_id, running) {
        (Some(run_id), true) if runner.stop(run_id) => Ok(setup),
        _ => Err(OpError::rejected(
            ErrorCode::NotFound,
            "no setup is running for this chat",
        )),
    }
}

/* copies again (never over a file), then runs the setup script */
pub async fn rerun_setup(
    store: &Store,
    runner: &ScriptRunner,
    folders: &crate::dispatch::folder_locks::FolderLocks,
    conversation: ConversationId,
) -> Result<WorktreeSetup, OpError> {
    folders
        .admit_chat(
            store,
            conversation,
            None,
            rerun_admitted(store, runner, conversation),
        )
        .await?
}

async fn rerun_admitted(
    store: &Store,
    runner: &ScriptRunner,
    conversation: ConversationId,
) -> Result<WorktreeSetup, OpError> {
    let meta = store.meta();
    let found = store
        .read(move |conn| {
            let worktree = live_worktree_of(conn, conversation)?;
            let folder = chat_folder(conn, conversation)?;
            let paths = match &folder.project {
                Some((project, _)) => env_copy_of(conn, *project)?,
                None => Vec::new(),
            };

            Ok((worktree, folder, paths))
        })
        .await?;
    let (Some(worktree), folder, paths) = found else {
        return Err(OpError::invalid("this chat has no worktree"));
    };

    if worktree.kind != WorktreeKind::Folder {
        return Err(OpError::invalid("this chat has no worktree folder"));
    }

    let Some((_, project)) = folder.project else {
        return Err(OpError::invalid("this chat has no project"));
    };
    let report = copy_env_files(Path::new(&project), Path::new(&worktree.path), &paths);
    let runner = runner.clone();
    let (setup, _) = store
        .write_then(
            move |tx| {
                save_copy(tx, conversation, Some(&report))?;

                let job = begin_setup(tx, conversation)?;

                Ok((load_setup(tx, meta, conversation)?, job))
            },
            move |(_, job)| {
                if let Some(job) = job {
                    runner.launch(job.clone());
                }
            },
        )
        .await?;

    Ok(setup)
}

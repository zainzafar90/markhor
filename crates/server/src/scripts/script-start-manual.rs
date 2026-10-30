use std::sync::Arc;

use markhor_contract::ids::ConversationId;
use markhor_contract::project_script::{ScriptTrigger, StartScriptRun};
use markhor_contract::reply::ErrorCode;

use crate::dispatch::folder_locks::FolderLocks;
use crate::op_error::OpError;
use crate::scripts::runner::ScriptRunner;
use crate::scripts::start::{Started, begin};
use crate::scripts::store::find_run;
use crate::store::handle::Store;

pub async fn start_run(
    store: &Store,
    runner: &ScriptRunner,
    folders: &Arc<FolderLocks>,
    conversation: ConversationId,
    body: StartScriptRun,
) -> Result<Started, OpError> {
    let (store, runner, folders) = (store.clone(), runner.clone(), folders.clone());

    tokio::spawn(async move {
        folders
            .admit_chat(
                &store,
                conversation,
                None,
                start_admitted(&store, &runner, conversation, body),
            )
            .await?
    })
    .await
    .map_err(|error| OpError::Persistence(format!("script start task failed: {error}")))?
}

/* same run_id and name replays */
async fn start_admitted(
    store: &Store,
    runner: &ScriptRunner,
    conversation: ConversationId,
    body: StartScriptRun,
) -> Result<Started, OpError> {
    let runner = runner.clone();
    let (started, _) = store
        .write_then(
            move |tx| {
                if let Some(run) = find_run(tx, body.run_id)? {
                    if run.conversation_id != conversation || run.name != body.name {
                        return Err(OpError::rejected(
                            ErrorCode::CommandIdConflict,
                            "run_id was already used for another run",
                        ));
                    }

                    return Ok((
                        Started {
                            replayed: true,
                            run,
                        },
                        None,
                    ));
                }

                let (run, job) = begin(
                    tx,
                    body.run_id,
                    conversation,
                    &body.name,
                    ScriptTrigger::Manual,
                )?;

                Ok((
                    Started {
                        replayed: false,
                        run,
                    },
                    Some(job),
                ))
            },
            move |(_, job)| {
                if let Some(job) = job {
                    runner.launch(job.clone());
                }
            },
        )
        .await?;

    Ok(started)
}

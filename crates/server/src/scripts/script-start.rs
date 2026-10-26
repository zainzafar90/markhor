use std::path::PathBuf;
use std::time::Duration;

use rusqlite::Connection;
use zenro_contract::ids::{ConversationId, ProjectId, ScriptRunId};
use zenro_contract::project_script::{
    ProjectScript, SETUP_SCRIPT, ScriptRun, ScriptTrigger, StartScriptRun,
};
use zenro_contract::reply::ErrorCode;

use crate::conversation::folder::chat_folder;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::process::marker::origin_marker;
use crate::scripts::process::ScriptJob;
use crate::scripts::runner::ScriptRunner;
use crate::scripts::store::{find_run, insert_run, is_running, load_scripts};
use crate::store::handle::Store;

pub struct Started {
    pub replayed: bool,
    pub run: ScriptRun,
}

fn job_for(
    run_id: ScriptRunId,
    conversation: ConversationId,
    script: &ProjectScript,
    (cwd, root): (&str, &str),
) -> ScriptJob {
    ScriptJob {
        run_id,
        origin: origin_marker(conversation),
        command: script.command.clone(),
        cwd: PathBuf::from(cwd),
        project_root: root.to_owned(),
        timeout: Duration::from_secs(u64::from(script.timeout_secs)),
    }
}

/* stores the run as running; never commits */
fn begin(
    conn: &Connection,
    run_id: ScriptRunId,
    conversation: ConversationId,
    name: &str,
    trigger: ScriptTrigger,
) -> Result<(ScriptRun, ScriptJob), OpError> {
    let folder = chat_folder(conn, conversation)?;
    let Some((project, root)) = folder.project else {
        return Err(OpError::not_found(
            "this chat has no project, so no scripts",
        ));
    };
    let Some(script) = find_script(conn, project, name)? else {
        return Err(OpError::not_found(format!(
            "the project has no script {name:.40}"
        )));
    };

    if is_running(conn, conversation, name)? {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            format!("{name} is already running in this chat"),
        ));
    }

    insert_run(conn, run_id, conversation, &script, trigger, &now(conn)?)?;

    let Some(run) = find_run(conn, run_id)? else {
        return Err(OpError::Persistence(
            "the new script run vanished".to_owned(),
        ));
    };

    Ok((
        run,
        job_for(run_id, conversation, &script, (&folder.cwd, &root)),
    ))
}

fn find_script(
    conn: &Connection,
    project: ProjectId,
    name: &str,
) -> Result<Option<ProjectScript>, OpError> {
    Ok(load_scripts(conn, project)?
        .into_iter()
        .find(|script| script.name == name))
}

/* same run_id and name replays */
pub async fn start_run(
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

/* inside chat create: a project setup script, if any */
pub fn begin_setup(
    conn: &Connection,
    conversation: ConversationId,
) -> Result<Option<ScriptJob>, OpError> {
    let folder = chat_folder(conn, conversation)?;
    let Some((project, _)) = folder.project else {
        return Ok(None);
    };

    if find_script(conn, project, SETUP_SCRIPT)?.is_none() {
        return Ok(None);
    }

    let run_id = ScriptRunId::new_v7();
    let (_, job) = begin(
        conn,
        run_id,
        conversation,
        SETUP_SCRIPT,
        ScriptTrigger::Setup,
    )?;

    Ok(Some(job))
}

/* a run no longer live returns as stored */
pub async fn stop_run(
    store: &Store,
    runner: &ScriptRunner,
    run_id: ScriptRunId,
) -> Result<Started, OpError> {
    let live = runner.stop(run_id);
    let run = store.read(move |conn| find_run(conn, run_id)).await?;
    let Some(run) = run else {
        return Err(OpError::not_found("script run not found"));
    };

    Ok(Started {
        replayed: !live,
        run,
    })
}

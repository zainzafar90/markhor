use std::path::PathBuf;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId, ScriptRunId};
use markhor_contract::project_script::{ProjectScript, SETUP_SCRIPT, ScriptRun, ScriptTrigger};
use markhor_contract::reply::ErrorCode;
use rusqlite::Connection;

use crate::conversation::folder::chat_folder;
use crate::journal::append::now;
use crate::op_error::OpError;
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
        origin: conversation.to_string(),
        command: script.command.clone(),
        cwd: PathBuf::from(cwd),
        project_root: root.to_owned(),
        timeout: Duration::from_secs(u64::from(script.timeout_secs)),
        env: Default::default(),
    }
}

/* stores the run as running; never commits */
pub(super) fn begin(
    conn: &Connection,
    run_id: ScriptRunId,
    conversation: ConversationId,
    name: &str,
    trigger: ScriptTrigger,
) -> Result<(ScriptRun, ScriptJob), OpError> {
    crate::worktree::move_state::require_settled(conn, conversation)?;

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

pub use crate::scripts::start_manual::start_run;

/* inside chat create: project setup script, if any */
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

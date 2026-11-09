use std::sync::Arc;

use markhor_contract::ids::ConversationId;
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::write::CreateConversation;

use crate::conversation::create::{CreateContext, create_conversation};
use crate::conversation::settings::change_settings;
use crate::conversation::settings_picks::settings_from_picks;
use crate::op_error::OpError;
use crate::schedule::claim::Claim;
use crate::schedule::ids::{click_conversation_id, run_conversation_id};
use crate::server_app::App;

pub(super) async fn make_chat(app: &Arc<App>, claim: &Claim) -> Result<ConversationId, OpError> {
    let task = &claim.task;

    let ScheduleTarget::NewChat {
        project_id,
        mode,
        harness,
        acp_agent,
        model,
        effort,
    } = &task.target
    else {
        return Err(OpError::Persistence("task has no chat to make".to_owned()));
    };

    let id = match claim.run.operation {
        Some(operation) => click_conversation_id(task.task_id, operation),
        None => run_conversation_id(task.task_id, claim.run.due_at),
    };

    let ctx = CreateContext {
        store: &app.store,
        data_dir: &app.data_dir,
        adapters: &app.submit.adapters,
        barriers: &app.barriers,
        scripts: &app.scripts,
        worktrees: &app.worktrees,
    };

    let body = CreateConversation {
        conversation_id: id,
        title: Some(task.name.clone()),
        cwd: None,
        harness: *harness,
        project_id: Some(*project_id),
        mode: Some(*mode),
        subagents: None,
        acp_agent: acp_agent.clone(),
        base: None,
        reuse_worktree: None,
        branch: None,
    };

    create_conversation(&ctx, body).await?;

    if let Some(settings) = settings_from_picks(model.clone(), effort.clone(), None) {
        change_settings(&app.store, id, settings).await?;
    }

    let run_id = claim.run.run_id.to_string();

    app.store
        .write(move |tx| {
            tx.execute(
                "UPDATE schedule_runs SET conversation_id = ?2 WHERE run_id = ?1",
                rusqlite::params![run_id, id.to_string()],
            )?;

            Ok(())
        })
        .await?;

    Ok(id)
}

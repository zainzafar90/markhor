/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/ThreadLaunchService.ts */

use std::path::Path;

use futures::future::join_all;
use markhor_contract::chat_group::{ChatGroupReply, CreateChatGroup, GroupPlacement};

use crate::chat_group::check::{Checked, Pending, check_group};
use crate::chat_group::plan::{Plan, plan_group};
use crate::conversation::acp::acp_choice;
use crate::conversation::title::auto_title;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::worktree::add::{AddRequest, AddedWorktree, add_worktree};
use crate::worktree::config::{WorktreeConfig, env_copy_of, load_config};

pub(super) enum Prepared {
    Ready(Option<AddedWorktree>),
    Failed(String),
}

pub async fn create_group(app: &App, body: CreateChatGroup) -> Result<ChatGroupReply, OpError> {
    let plan = plan_group(&body)?;
    let meta = app.store.meta();
    let (read_body, read_plan) = (body.clone(), plan.clone());
    let checked = app
        .store
        .read(move |conn| check_group(conn, meta, &read_body, &read_plan))
        .await?;
    let project_id = checked.project.as_ref().map(|project| project.project_id);
    let (config, copy_paths) = app
        .store
        .read(move |conn| {
            let paths = match project_id {
                Some(id) => env_copy_of(conn, id)?,
                None => Vec::new(),
            };

            Ok((load_config(conn)?, paths))
        })
        .await?;
    let settings = (config, copy_paths);
    let prepared = prepare(app, &body, &plan, &checked, &settings).await;

    let rollback: Vec<_> = prepared
        .iter()
        .filter_map(|(_, outcome)| match outcome {
            Prepared::Ready(Some(added)) if added.created => Some(added.clone()),
            _ => None,
        })
        .collect();
    let project_path = checked.project.as_ref().map(|project| project.path.clone());
    let result = crate::chat_group::commit::commit(app, body, plan, checked, prepared).await;

    if result.is_err()
        && let Some(project) = project_path
    {
        for added in rollback {
            crate::worktree::add_rollback::rollback_created(
                &app.worktrees,
                Path::new(&project),
                &added,
            )
            .await?;
        }
    }

    result
}

async fn prepare(
    app: &App,
    body: &CreateChatGroup,
    plan: &Plan,
    checked: &Checked,
    settings: &(WorktreeConfig, Vec<String>),
) -> Vec<(usize, Prepared)> {
    let adds = checked.pending.iter().map(|pending| async move {
        (
            pending.position,
            prepare_one(app, (body, plan, checked), pending, settings).await,
        )
    });

    join_all(adds).await
}

async fn prepare_one(
    app: &App,
    (body, plan, checked): (&CreateChatGroup, &Plan, &Checked),
    pending: &Pending,
    (config, copy_paths): &(WorktreeConfig, Vec<String>),
) -> Prepared {
    let planned = &plan.targets[pending.position];
    let harness = planned.target.harness;

    if app.submit.adapters.get(harness).is_none() {
        return Prepared::Failed(format!("{} is not enabled on this server", planned.label));
    }

    if let Err(error) = acp_choice(
        harness,
        planned.target.acp_agent.as_ref(),
        &app.submit.adapters,
    ) {
        return Prepared::Failed(error.to_string());
    }

    let Some(project) = checked
        .project
        .as_ref()
        .filter(|_| body.placement == GroupPlacement::Worktree && !pending.chat_exists)
    else {
        return Prepared::Ready(None);
    };

    let branch_title = auto_title(&body.text);
    let request = AddRequest {
        project: Path::new(&project.path),
        project_id: project.project_id,
        conversation_id: planned.target.conversation_id,
        title: branch_title.as_deref(),
        base: body.base.as_deref(),
        config,
        copy_paths,
    };

    match add_worktree(request).await {
        Ok(added) => Prepared::Ready(Some(added)),
        Err(error) => {
            tracing::warn!(group_id = %body.group_id, %error, "group worktree failed");

            Prepared::Failed(format!("worktree failed: {error}"))
        }
    }
}

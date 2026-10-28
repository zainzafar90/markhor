use std::path::Path;

use futures::future::join_all;
use zenro_contract::chat_group::{
    ChatGroupReply, CreateChatGroup, GroupMemberState, GroupPlacement,
};

use crate::fan_out::check::{Checked, Pending, check_group, conflict};
use crate::fan_out::plan::{Plan, plan_group};
use crate::fan_out::rows::{find_group, insert_group, member_state, save_member};
use crate::fan_out::start::{StartContext, start_target};
use crate::fan_out::view::group_view;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::scripts::process::ScriptJob;
use crate::server_app::App;
use crate::worktree::add::{AddRequest, AddedWorktree, add_worktree};
use crate::worktree::config::{WorktreeConfig, env_copy_of, load_config};

enum Prepared {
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

    commit(app, body, plan, checked, prepared).await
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

    let Some(project) = checked
        .project
        .as_ref()
        .filter(|_| body.placement == GroupPlacement::Worktree && !pending.chat_exists)
    else {
        return Prepared::Ready(None);
    };

    let request = AddRequest {
        project: Path::new(&project.path),
        project_id: project.project_id,
        conversation_id: planned.target.conversation_id,
        title: None,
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

struct Committed {
    reply: ChatGroupReply,
    setups: Vec<ScriptJob>,
    queued: bool,
}

async fn commit(
    app: &App,
    body: CreateChatGroup,
    plan: Plan,
    checked: Checked,
    prepared: Vec<(usize, Prepared)>,
) -> Result<ChatGroupReply, OpError> {
    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let data_dir = app.data_dir.clone();
    let (scripts, scheduler) = (app.scripts.clone(), app.scheduler.clone());
    let replayed = checked.replayed;
    let project = checked.project;

    let committed = app
        .store
        .write_then(
            move |tx| {
                let cx = StartContext {
                    meta,
                    adapters: &adapters,
                    body: &body,
                    project: project.as_ref(),
                    data_dir: &data_dir,
                };

                write_group(tx, &cx, &plan, prepared, replayed)
            },
            move |committed: &Committed| {
                for job in &committed.setups {
                    scripts.launch(job.clone());
                }

                if committed.queued {
                    scheduler.notify_one();
                }
            },
        )
        .await?;

    Ok(committed.reply)
}

fn write_group(
    tx: &rusqlite::Transaction<'_>,
    cx: &StartContext<'_>,
    plan: &Plan,
    prepared: Vec<(usize, Prepared)>,
    replayed: bool,
) -> Result<Committed, OpError> {
    let group = cx.body.group_id;

    match find_group(tx, group)? {
        Some(stored) if stored.fingerprint != plan.fingerprint => return Err(conflict()),
        Some(_) => {}
        None => insert_group(
            tx,
            group,
            plan,
            cx.body.placement,
            cx.body.project_id,
            &now(tx)?,
        )?,
    }

    let mut setups = Vec::new();
    let mut queued = false;

    for (position, outcome) in prepared {
        if member_state(tx, group, position)? == Some(GroupMemberState::Started) {
            continue;
        }

        let planned = &plan.targets[position];

        match outcome {
            Prepared::Failed(reason) => save_member(tx, group, position, planned, Some(&reason))?,
            Prepared::Ready(added) => {
                let started = start_target(tx, cx, planned, added)?;

                setups.extend(started.setup);
                queued |= started.queued;
                save_member(tx, group, position, planned, None)?;
            }
        }
    }

    let Some(view) = group_view(tx, group)? else {
        return Err(OpError::Persistence(
            "group row missing after write".to_owned(),
        ));
    };

    Ok(Committed {
        reply: ChatGroupReply {
            environment_id: cx.meta.environment_id,
            replayed,
            group: view,
        },
        setups,
        queued,
    })
}

use rusqlite::OptionalExtension;

use markhor_contract::chat_group::{ChatGroupReply, CreateChatGroup, GroupMemberState};

use crate::chat_group::check::{Checked, conflict};
use crate::chat_group::create::Prepared;
use crate::chat_group::plan::Plan;
use crate::chat_group::rows::{find_group, insert_group, member_state, save_member};
use crate::chat_group::start::{StartContext, start_target};
use crate::chat_group::view::group_view;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::scripts::process::ScriptJob;
use crate::server_app::App;

struct Committed {
    reply: ChatGroupReply,
    setups: Vec<ScriptJob>,
    queued: bool,
}

pub(super) async fn commit(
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

    let chats: Vec<_> = prepared
        .iter()
        .map(|(position, _)| plan.targets[*position].target.conversation_id)
        .collect();
    let created: Vec<_> = prepared
        .iter()
        .filter_map(|(_, outcome)| match outcome {
            Prepared::Ready(Some(added)) => Some(added.folder.clone()),
            _ => None,
        })
        .collect();
    let admission = app.store.read(move |conn| {
        let mut folders = created;

        for chat in chats {
            let cwd = conn
                .query_row(
                    "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                    [chat.to_string()],
                    |row| row.get::<_, String>(0),
                )
                .optional()?;

            folders.extend(cwd);
        }

        Ok(folders)
    });
    let committed = app
        .folder_locks
        .admit_folders(
            admission,
            app.store.write_then(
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
            ),
        )
        .await??;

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

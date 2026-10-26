use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use zenro_contract::chat_group::{CreateChatGroup, GroupPlacement, GroupTarget};
use zenro_contract::harness::Harness;
use zenro_contract::ids::GroupId;

use crate::conversation::title::auto_title;
use crate::fan_out::plan::PlannedTarget;
use crate::fan_out::start::{StartContext, start_target};
use crate::mcp::children::record_creation;
use crate::mcp::create_check::{Checked, Fresh, Ids, Request, check};
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::ids::{child_chat_id, first_message_id};
use crate::mcp::limits::Budget;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{check_key, check_text, parse_args};
use crate::mcp::tool_output::ToolOutput;
use crate::op_error::OpError;
use crate::scripts::process::ScriptJob;
use crate::server_app::App;
use crate::worktree::add::{AddedWorktree, add_worktree};

const FALLBACK_TITLE: &str = "Agent task";

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Folder {
    #[default]
    Worktree,
    SameFolder,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    key: String,
    agent: Harness,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    effort: Option<String>,
    prompt: String,
    #[serde(default)]
    folder: Folder,
}

enum Made {
    Replayed,
    Started { setup: Option<ScriptJob> },
}

pub async fn create_chat(app: &Arc<App>, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;

    check_key(&args.key)?;
    check_text("prompt", &args.prompt)?;

    let parent = scope.conversation_id;
    let ids = Ids {
        chat: child_chat_id(parent, &args.key),
        command: first_message_id(parent, &args.key),
    };
    let placement = match args.folder {
        Folder::Worktree => GroupPlacement::Worktree,
        Folder::SameFolder => GroupPlacement::InFolder,
    };
    let request = Arc::new(Request {
        harness: args.agent,
        model: args.model,
        effort: args.effort,
        prompt: args.prompt,
        placement,
    });
    let now = now_unix(app)?;

    /* one create at a time, so the caps cannot be raced */
    let _one_at_a_time = app.mcp.creating().await;
    let probe = (app.submit.adapters.clone(), request.clone());
    let first = app
        .store
        .read(move |conn| check(conn, &probe.0, scope, &probe.1, ids, now))
        .await?;
    let made = match first {
        Checked::Replay => Made::Replayed,
        Checked::Fresh(fresh) => start(app, scope, &request, ids, *fresh, now).await?,
    };

    if let Made::Started { setup: Some(job) } = &made {
        app.scripts.launch(job.clone());
    }

    app.submit.scheduler.notify_one();

    Ok(ToolOutput::on(
        json!({
            "chat_id": ids.chat,
            "agent": request.harness,
            "status": "queued",
            "replayed": matches!(made, Made::Replayed)
        }),
        ids.chat,
    ))
}

fn now_unix(app: &App) -> McpResult<i64> {
    app.barriers
        .clock()
        .now_unix()
        .map_err(|error| McpFailure::from(OpError::Persistence(error)))
}

async fn start(
    app: &Arc<App>,
    scope: McpScope,
    request: &Arc<Request>,
    ids: Ids,
    fresh: Fresh,
    now: i64,
) -> McpResult<Made> {
    let parent = scope.conversation_id;

    app.mcp
        .windows()
        .admit(parent, Budget::Creates)
        .map_err(|limited| {
            McpFailure::refused(format!(
                "at most 6 new chats a minute; retry in {} seconds",
                limited.retry_after_secs
            ))
        })?;

    let added = prepare(request, ids, &fresh).await?;
    let (meta, adapters) = (app.store.meta(), app.submit.adapters.clone());
    let (data_dir, request) = (app.data_dir.clone(), request.clone());
    let project = fresh.project.clone();

    let made = app
        .store
        .write(move |tx| {
            let again = check(tx, &adapters, scope, &request, ids, now)?;

            if matches!(again, Checked::Replay) {
                return Ok(Made::Replayed);
            }

            let body = synthetic_body(&request, ids, &project);
            let planned = planned_target(&body, &request, &fresh);
            let cx = StartContext {
                meta,
                adapters: &adapters,
                body: &body,
                project: Some(&project),
                data_dir: &data_dir,
            };
            let started = start_target(tx, &cx, &planned, added)?;

            record_creation(tx, &ids.chat.to_string(), parent, "chat", now)?;

            Ok(Made::Started {
                setup: started.setup,
            })
        })
        .await?;

    Ok(made)
}

async fn prepare(request: &Request, ids: Ids, fresh: &Fresh) -> McpResult<Option<AddedWorktree>> {
    if request.placement != GroupPlacement::Worktree {
        return Ok(None);
    }

    match add_worktree(Path::new(&fresh.project.path), ids.chat).await {
        Ok(added) => Ok(Some(added)),
        Err(error) => {
            tracing::info!(%error, "mcp child worktree refused");

            Err(McpFailure::refused(format!(
                "could not make a worktree: {error}"
            )))
        }
    }
}

/* the one-chat shape the group start path already understands */
fn synthetic_body(
    request: &Request,
    ids: Ids,
    project: &zenro_contract::project::Project,
) -> CreateChatGroup {
    CreateChatGroup {
        group_id: GroupId(uuid::Uuid::nil()),
        text: request.prompt.clone(),
        project_id: Some(project.project_id),
        placement: request.placement,
        targets: vec![GroupTarget {
            conversation_id: ids.chat,
            command_id: ids.command,
            harness: request.harness,
            model: request.model.clone(),
            effort: request.effort.clone(),
            permission_mode: None,
        }],
        attachments: Vec::new(),
        images_as_files: false,
    }
}

fn planned_target(body: &CreateChatGroup, request: &Request, fresh: &Fresh) -> PlannedTarget {
    let title = auto_title(&request.prompt).unwrap_or_else(|| FALLBACK_TITLE.to_owned());

    PlannedTarget {
        target: body.targets[0].clone(),
        label: title.clone(),
        title,
        settings: fresh.settings.clone(),
    }
}

use std::sync::Arc;

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_group::GroupPlacement;
use markhor_contract::harness::Harness;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::chat_group::start::{StartContext, start_target};
use crate::mcp::children::record_creation;
use crate::mcp::create_check::{Checked, Fresh, Ids, Request, check};
use crate::mcp::create_parts::{folder_project, planned_target, prepare, synthetic_body};
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::ids::{child_chat_id, first_message_id};
use crate::mcp::journal::record_ok_in;
use crate::mcp::limits::Budget;
use crate::mcp::project_tools::ToolGroup;
use crate::mcp::scoped::{read_in_scope, write_in_scope};
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{check_key, check_text, parse_args};
use crate::mcp::tool_output::ToolOutput;
use crate::op_error::OpError;
use crate::scripts::process::ScriptJob;
use crate::server_app::App;
use crate::worktree::discard::discard_worktree;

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
    acp_agent: Option<AcpAgentId>,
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
        acp_agent: args.acp_agent,
        model: args.model,
        effort: args.effort,
        prompt: args.prompt,
        placement,
    });
    let now = now_unix(app)?;

    let _one_at_a_time = app.mcp.creating().await;
    let probe = (app.submit.adapters.clone(), request.clone());
    let first = app
        .store
        .read(move |conn| check(conn, &probe.0, scope, &probe.1, ids, now))
        .await?;
    let made = match first {
        Checked::Replay => Made::Replayed,
        Checked::Fresh(fresh) => start(app, scope, &request, ids, &fresh, now).await?,
    };

    if let Made::Started { setup: Some(job) } = &made {
        app.scripts.launch(job.clone());
    }

    app.submit.scheduler.notify_one();

    let output = ToolOutput::on(
        json!({
            "chat_id": ids.chat,
            "agent": request.harness,
            "status": "queued",
            "replayed": matches!(made, Made::Replayed)
        }),
        ids.chat,
    );

    Ok(match made {
        Made::Started { .. } => output.journaled(),
        Made::Replayed => output,
    })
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
    fresh: &Fresh,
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

    /* waited across a switch-off: recheck before making anything */
    read_in_scope(&app.store, &app.mcp, scope, ToolGroup::Chat, |_| Ok(())).await?;

    let added = prepare(&app.store, request, ids, fresh).await?;
    let (meta, adapters) = (app.store.meta(), app.submit.adapters.clone());
    let (data_dir, request) = (app.data_dir.clone(), request.clone());
    let leftover = added.clone();
    let project_folder = std::path::PathBuf::from(&fresh.project.path);

    /* prepare took time; recheck tools and parent */
    let made = write_in_scope(&app.store, &app.mcp, scope, move |tx| {
        let current = match check(tx, &adapters, scope, &request, ids, now)? {
            Checked::Replay => return Ok(Made::Replayed),
            Checked::Fresh(current) => current,
        };
        let body = synthetic_body(&request, ids, &current.project);
        let planned = planned_target(&body, &request, &current);
        let project = folder_project(tx, parent, &request, &current.project)?;
        let cx = StartContext {
            meta,
            adapters: &adapters,
            body: &body,
            project: Some(&project),
            data_dir: &data_dir,
        };
        let started = start_target(tx, &cx, &planned, added)?;

        record_creation(tx, &ids.chat.to_string(), parent, "chat", now)?;
        record_ok_in(tx, meta, scope, "create_chat", Some(ids.chat))?;

        Ok(Made::Started {
            setup: started.setup,
        })
    })
    .await;

    match made {
        Ok(made) => Ok(made),
        Err(error) => {
            /* refusal is final; the made folder would orphan */
            if let (Some(added), OpError::Rejected { .. }) = (leftover, &error) {
                discard_worktree(&project_folder, &added).await;
            }

            Err(error.into())
        }
    }
}

use markhor_contract::harness::Harness;
use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::{
    CreateScheduleTask, DEFAULT_CATCH_UP_MINUTES, DEFAULT_LIMIT_GUARD_PERCENT, ScheduleCreator,
};
use markhor_contract::write::ConversationMode;
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::mcp::children::{MAX_TASKS_PER_DAY, made_today, record_creation};
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::ids::task_id;
use crate::mcp::journal::record_ok_in;
use crate::mcp::scoped::write_in_scope;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{check_key, check_text, parse_args};
use crate::mcp::tool_output::ToolOutput;
use crate::mcp::tool_schedule_manage::{delete_task_of_chat, run_task_now};
use crate::op_error::OpError;
use crate::schedule::ops::create_in;
use crate::schedule::task_row::find_task;
use crate::server_app::App;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Where {
    ThisChat,
    #[default]
    NewChat,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    key: String,
    name: String,
    prompt: String,
    schedule: Schedule,
    time_zone: String,
    #[serde(default)]
    target: Where,
    #[serde(default)]
    agent: Option<Harness>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    effort: Option<String>,
}

fn names_an_agent(args: &Args) -> bool {
    args.agent.is_some() || args.model.is_some() || args.effort.is_some()
}

/* always saved paused: a person turns it on */
pub async fn schedule_task(
    app: &Arc<App>,
    scope: McpScope,
    mut args: Value,
    request_id: &Value,
) -> McpResult<ToolOutput> {
    let action = args
        .as_object_mut()
        .and_then(|map| map.remove("action"))
        .unwrap_or_else(|| json!("create"));

    match action.as_str() {
        Some("create") => create_task(app, scope, args).await,
        Some("delete") => delete_task_of_chat(app, scope, args).await,
        Some("run_now") => run_task_now(app, scope, args, request_id).await,
        _ => Err(McpFailure::refused("action is create, delete or run_now")),
    }
}

async fn create_task(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;

    check_key(&args.key)?;
    check_text("prompt", &args.prompt)?;

    if matches!(args.target, Where::ThisChat) && names_an_agent(&args) {
        return Err(McpFailure::refused(
            "agent, model and effort apply only to target new_chat",
        ));
    }

    let parent = scope.conversation_id;
    let id = task_id(parent, &args.key);

    let target = match args.target {
        Where::ThisChat => ScheduleTarget::Chat {
            conversation_id: parent,
        },
        Where::NewChat => ScheduleTarget::NewChat {
            project_id: scope.project_id,
            mode: ConversationMode::Worktree,
            harness: args.agent,
            acp_agent: None,
            model: args.model,
            effort: args.effort,
        },
    };

    let body = CreateScheduleTask {
        task_id: id,
        name: args.name,
        prompt: args.prompt,
        schedule: args.schedule,
        time_zone: args.time_zone,
        target,
        enabled: false,
        catch_up_minutes: DEFAULT_CATCH_UP_MINUTES,
        limit_guard_percent: DEFAULT_LIMIT_GUARD_PERCENT,
    };

    let now = app
        .barriers
        .clock()
        .now_unix()
        .map_err(|error| McpFailure::from(OpError::Persistence(error)))?;

    let adapters = app.submit.adapters.clone();
    let meta = app.store.meta();

    let (view, replayed) = write_in_scope(&app.store, &app.mcp, scope, move |tx| {
        if find_task(tx, id)?.is_none() && made_today(tx, parent, "task", now)? >= MAX_TASKS_PER_DAY
        {
            return Err(OpError::invalid(format!(
                "at most {MAX_TASKS_PER_DAY} proposed tasks a day"
            )));
        }

        let created = create_in(tx, &adapters, &body, ScheduleCreator::Agent, now, None)?;

        record_creation(tx, &id.to_string(), parent, "task", now)?;
        record_ok_in(tx, meta, scope, "schedule_task", None)?;

        Ok(created)
    })
    .await?;

    Ok(ToolOutput::plain(json!({
        "task_id": view.task_id,
        "name": view.name,
        "enabled": view.enabled,
        "paused_reason": view.paused_reason,
        "replayed": replayed
    }))
    .journaled())
}

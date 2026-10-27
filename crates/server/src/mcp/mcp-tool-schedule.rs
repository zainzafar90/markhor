use serde::Deserialize;
use serde_json::{Value, json};
use zenro_contract::schedule_plan::{Schedule, ScheduleTarget};
use zenro_contract::schedule_task::{
    CreateScheduleTask, DEFAULT_CATCH_UP_MINUTES, DEFAULT_LIMIT_GUARD_PERCENT, ScheduleCreator,
};
use zenro_contract::write::ConversationMode;

use crate::mcp::attach::require_tools_on;
use crate::mcp::children::{MAX_TASKS_PER_DAY, made_today, record_creation};
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::ids::task_id;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{check_key, check_text, parse_args};
use crate::mcp::tool_output::ToolOutput;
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
}

/* always saved paused: a person turns it on */
pub async fn schedule_task(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;

    check_key(&args.key)?;
    check_text("prompt", &args.prompt)?;

    let parent = scope.conversation_id;
    let id = task_id(parent, &args.key);
    let target = match args.target {
        Where::ThisChat => ScheduleTarget::Chat {
            conversation_id: parent,
        },
        Where::NewChat => ScheduleTarget::NewChat {
            project_id: scope.project_id,
            mode: ConversationMode::Worktree,
            harness: None,
            model: None,
            effort: None,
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
    let sessions = app.mcp.clone();
    let (view, replayed) = app
        .store
        .write(move |tx| {
            require_tools_on(tx, &sessions, scope)?;

            if find_task(tx, id)?.is_none()
                && made_today(tx, parent, "task", now)? >= MAX_TASKS_PER_DAY
            {
                return Err(OpError::invalid(format!(
                    "at most {MAX_TASKS_PER_DAY} proposed tasks a day"
                )));
            }

            let created = create_in(tx, &adapters, &body, ScheduleCreator::Agent, now, None)?;

            record_creation(tx, &id.to_string(), parent, "task", now)?;

            Ok(created)
        })
        .await?;

    Ok(ToolOutput::plain(json!({
        "task_id": view.task_id,
        "name": view.name,
        "enabled": view.enabled,
        "paused_reason": view.paused_reason,
        "replayed": replayed
    })))
}

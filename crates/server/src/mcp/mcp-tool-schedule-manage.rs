use std::sync::Arc;

use markhor_contract::ids::ScheduleTaskId;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::ids::{run_now_operation, task_id};
use crate::mcp::journal::record_ok_in;
use crate::mcp::scoped::write_in_scope_then;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{check_key, parse_args};
use crate::mcp::tool_output::ToolOutput;
use crate::op_error::OpError;
use crate::schedule::claim::claim_manual;
use crate::schedule::edit::delete_in;
use crate::schedule::task_row::find_task;
use crate::schedule::timer::launch;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    key: String,
}

/* id derives from this chat: own tasks only */
fn own_task(
    tx: &rusqlite::Transaction<'_>,
    scope: McpScope,
    key: &str,
) -> Result<ScheduleTaskId, OpError> {
    let id = task_id(scope.conversation_id, key);

    find_task(tx, id)?.ok_or_else(|| OpError::not_found("no task of yours has that key"))?;

    Ok(id)
}

fn parse_key(mut args: Value) -> McpResult<String> {
    if let Some(map) = args.as_object_mut() {
        map.remove("action");
    }

    let args: Args = parse_args(args)?;

    check_key(&args.key)?;

    Ok(args.key)
}

pub async fn delete_task_of_chat(
    app: &Arc<App>,
    scope: McpScope,
    args: Value,
) -> McpResult<ToolOutput> {
    let key = parse_key(args)?;
    let meta = app.store.meta();
    let wake = app.schedule_wake.clone();

    let id = write_in_scope_then(
        &app.store,
        &app.mcp,
        scope,
        move |tx| {
            let id = own_task(tx, scope, &key)?;

            delete_in(tx, id)?;
            record_ok_in(tx, meta, scope, "schedule_task", None)?;

            Ok(id)
        },
        move |_| wake.notify_one(),
    )
    .await?;

    Ok(ToolOutput::plain(json!({ "task_id": id, "deleted": true })).journaled())
}

pub async fn run_task_now(
    app: &Arc<App>,
    scope: McpScope,
    args: Value,
    request_id: &Value,
) -> McpResult<ToolOutput> {
    let key = parse_key(args)?;
    let operation = run_now_operation_of(scope, request_id, &key)?;
    let now = app
        .barriers
        .clock()
        .now_unix()
        .map_err(|error| McpFailure::from(OpError::Persistence(error)))?;
    let launcher = app.clone();
    let meta = app.store.meta();

    let claim = write_in_scope_then(
        &app.store,
        &app.mcp,
        scope,
        move |tx| {
            let id = own_task(tx, scope, &key)?;
            let claim = claim_manual(tx, id, now, operation)?;

            record_ok_in(tx, meta, scope, "schedule_task", None)?;

            Ok(claim)
        },
        move |claim| launch(&launcher, claim.clone()),
    )
    .await?;

    Ok(ToolOutput::plain(json!({
        "task_id": claim.task.task_id,
        "run_id": claim.run.run_id
    }))
    .journaled())
}

fn run_now_operation_of(scope: McpScope, request_id: &Value, key: &str) -> McpResult<Uuid> {
    if request_id.is_null() {
        return Err(McpFailure::refused("run_now needs a request id"));
    }

    Ok(run_now_operation(
        scope.conversation_id,
        scope.run_id,
        scope.session,
        &request_id.to_string(),
        key,
    ))
}

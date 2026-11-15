use std::sync::Arc;

use markhor_contract::agent_mcp::McpOutcome;
use markhor_contract::ids::ConversationId;
use serde_json::Value;

use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::journal::{call_of, record};
use crate::mcp::limits::Budget;
use crate::mcp::project_tools::read_project_tools;
use crate::mcp::scoped::read_in_scope;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_catalog::find_tool;
use crate::mcp::tool_dispatch::dispatch;
use crate::server_app::App;

pub struct ToolReply {
    pub text: String,
    pub is_error: bool,
}

struct Turned {
    failure: McpFailure,
    /* rate-limited flood journals once, not per call */
    journal: bool,
}

pub async fn run_tool(
    app: &Arc<App>,
    scope: McpScope,
    name: &str,
    args: Value,
    request_id: &Value,
) -> ToolReply {
    let (outcome, target, reply) = match admit(app, scope, name).await {
        Err(turned) => {
            let reply = failure_reply(&turned.failure);

            if !turned.journal {
                return reply;
            }

            (McpOutcome::Refused, None, reply)
        }
        Ok(()) => {
            let result = still_allowed(
                app,
                scope,
                name,
                dispatch(app, scope, name, args, request_id).await,
            )
            .await;
            let journaled = result.as_ref().is_ok_and(|output| output.journaled);
            let finished = finished(result);

            if journaled {
                return finished.2;
            }

            finished
        }
    };
    let reason = (outcome != McpOutcome::Ok).then(|| reply.text.clone());
    let call = call_of(name, outcome, reason.as_deref(), target);

    if let Err(error) = record(&app.store, scope, call).await {
        tracing::error!(%error, tool = name, chat = %scope.conversation_id, "mcp call not journaled");
    }

    reply
}

/* read outliving switch-off must not hand result over */
async fn still_allowed(
    app: &Arc<App>,
    scope: McpScope,
    name: &str,
    result: McpResult<crate::mcp::tool_output::ToolOutput>,
) -> McpResult<crate::mcp::tool_output::ToolOutput> {
    let readable = find_tool(name).filter(|tool| tool.read_only);

    let (Some(tool), true) = (readable, result.is_ok()) else {
        return result;
    };

    read_in_scope(&app.store, &app.mcp, scope, tool.group, |_| Ok(()))
        .await
        .map_err(McpFailure::from)?;

    result
}

fn finished(
    result: McpResult<crate::mcp::tool_output::ToolOutput>,
) -> (McpOutcome, Option<ConversationId>, ToolReply) {
    match result {
        Ok(output) => (
            McpOutcome::Ok,
            output.target,
            ToolReply {
                text: output.value.to_string(),
                is_error: false,
            },
        ),
        Err(failure) => {
            let outcome = match failure {
                McpFailure::Refused(_) => McpOutcome::Refused,
                McpFailure::Failed(_) => McpOutcome::Failed,
            };

            (outcome, None, failure_reply(&failure))
        }
    }
}

fn failure_reply(failure: &McpFailure) -> ToolReply {
    ToolReply {
        text: failure.reason().to_owned(),
        is_error: true,
    }
}

async fn admit(app: &Arc<App>, scope: McpScope, name: &str) -> Result<(), Turned> {
    let refuse = |reason: &str| Turned {
        failure: McpFailure::refused(reason),
        journal: true,
    };

    /* first, so refused names count toward the cap */
    app.mcp
        .windows()
        .admit(scope.conversation_id, Budget::Calls)
        .map_err(|limited| Turned {
            failure: McpFailure::refused(format!(
                "too many {}; retry in {} seconds",
                Budget::Calls.label(),
                limited.retry_after_secs
            )),
            journal: limited.first,
        })?;

    let Some(tool) = find_tool(name) else {
        return Err(refuse("unknown tool"));
    };

    if !app.submit.active_runs.is_active(scope.run_id) {
        return Err(refuse("this chat has no run in progress"));
    }

    let project = scope.project_id;
    let tools = app
        .store
        .read(move |conn| read_project_tools(conn, project))
        .await
        .map_err(|error| Turned {
            failure: McpFailure::from(error),
            journal: true,
        })?;

    if !tools.allows(tool.group) {
        return Err(refuse("this tool is turned off for this project"));
    }

    /* after the tools read; flips revoke before commit */
    if !app.mcp.is_current(scope) {
        return Err(refuse("agent tools changed; this token has ended"));
    }

    Ok(())
}

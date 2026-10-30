use std::sync::Arc;

use markhor_contract::agent_mcp::McpOutcome;
use markhor_contract::ids::ConversationId;
use serde_json::Value;

use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::journal::{call_of, record};
use crate::mcp::limits::Budget;
use crate::mcp::scoped::read_in_scope;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_catalog::find_tool;
use crate::mcp::tool_dispatch::dispatch;
use crate::server_app::App;

pub struct ToolReply {
    pub text: String,
    pub is_error: bool,
}

/* a call that is turned away before it runs */
struct Turned {
    failure: McpFailure,
    /* a rate-limited flood is journaled once, not per call */
    journal: bool,
}

pub async fn run_tool(app: &Arc<App>, scope: McpScope, name: &str, args: Value) -> ToolReply {
    let (outcome, target, reply) = match admit(app, scope, name).await {
        Err(turned) => {
            let reply = failure_reply(&turned.failure);

            if !turned.journal {
                return reply;
            }

            (McpOutcome::Refused, None, reply)
        }
        Ok(()) => {
            finished(still_allowed(app, scope, name, dispatch(app, scope, name, args).await).await)
        }
    };
    let reason = (outcome != McpOutcome::Ok).then(|| reply.text.clone());
    let call = call_of(name, outcome, reason.as_deref(), target);

    if let Err(error) = record(&app.store, scope, call).await {
        tracing::error!(%error, tool = name, chat = %scope.conversation_id, "mcp call not journaled");
    }

    reply
}

/* a read that outlived the switch-off must not hand its result over */
async fn still_allowed(
    app: &Arc<App>,
    scope: McpScope,
    name: &str,
    result: McpResult<crate::mcp::tool_output::ToolOutput>,
) -> McpResult<crate::mcp::tool_output::ToolOutput> {
    let read_only = find_tool(name).is_some_and(|tool| tool.read_only);

    if !read_only || result.is_err() {
        return result;
    }

    read_in_scope(&app.store, &app.mcp, scope, |_| Ok(()))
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

    /* first, so refused names count toward the journal's write cap */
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

    if find_tool(name).is_none() {
        return Err(refuse("unknown tool"));
    }

    if !app.submit.active_runs.is_active(scope.run_id) {
        return Err(refuse("this chat has no run in progress"));
    }

    Ok(())
}

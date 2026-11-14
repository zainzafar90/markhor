use std::sync::Arc;

use serde_json::Value;

use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_create::create_chat;
use crate::mcp::tool_lists::{list_agents, list_chats, list_scheduled_tasks};
use crate::mcp::tool_message::{send_message, stop_chat};
use crate::mcp::tool_next_step::next_step;
use crate::mcp::tool_output::ToolOutput;
use crate::mcp::tool_read_chat::read_chat;
use crate::mcp::tool_schedule::schedule_task;
use crate::mcp::tool_show_file::show_file;
use crate::mcp::tool_wait::wait_for_turn;
use crate::mcp::tool_whoami::whoami;
use crate::server_app::App;

/* every catalog name handled here; a test checks */
pub async fn dispatch(
    app: &Arc<App>,
    scope: McpScope,
    name: &str,
    args: Value,
    request_id: &Value,
) -> McpResult<ToolOutput> {
    match name {
        "whoami" => whoami(app, scope).await,
        "list_agents" => list_agents(app, scope).await,
        "list_chats" => list_chats(app, scope).await,
        "read_chat" => read_chat(app, scope, args).await,
        "create_chat" => create_chat(app, scope, args).await,
        "send_message" => send_message(app, scope, args).await,
        "wait_for_turn" => wait_for_turn(app, scope, args).await,
        "stop_chat" => stop_chat(app, scope, args).await,
        "schedule_task" => schedule_task(app, scope, args, request_id).await,
        "list_scheduled_tasks" => list_scheduled_tasks(app, scope).await,
        "show_file" => show_file(app, scope, args).await,
        "next_step" => next_step(args).await,
        _ => Err(McpFailure::refused("unknown tool")),
    }
}

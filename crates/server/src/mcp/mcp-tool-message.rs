use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::ids::CommandId;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::command::active::active_run;
use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::command::wake::wake;
use crate::mcp::children::{require_own_child, require_within_ceiling};
use crate::mcp::children_room::require_room_to_wake;
use crate::mcp::failure::McpResult;
use crate::mcp::ids::message_id;
use crate::mcp::journal::record_ok_in;
use crate::mcp::scoped::write_in_scope_then;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{check_key, check_text, parse_args, parse_chat};
use crate::mcp::tool_output::ToolOutput;
use crate::op_error::OpError;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SendArgs {
    key: String,
    chat_id: String,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StopArgs {
    chat_id: String,
}

pub async fn send_message(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: SendArgs = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;

    check_key(&args.key)?;
    check_text("text", &args.text)?;

    let parent = scope.conversation_id;
    let command = message_id(parent, chat, &args.key);
    let body = text_command(command, CommandKind::QueueNext, args.text);
    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let (scheduler, active_runs) = (app.submit.scheduler.clone(), app.submit.active_runs.clone());
    let accepted = app
        .folder_locks
        .admit_send(
            &app.store,
            chat,
            Some(command),
            write_in_scope_then(
                &app.store,
                &app.mcp,
                scope,
                move |tx| {
                    require_own_child(tx, parent, chat)?;
                    require_within_ceiling(tx, parent, chat)?;
                    require_room_to_wake(tx, parent, chat, command)?;

                    let accepted = accept(tx, meta, &adapters, chat, &body)?;

                    record_ok_in(tx, meta, scope, "send_message", Some(chat))?;

                    Ok(accepted)
                },
                move |accepted| wake(&accepted.wake, &scheduler, &active_runs),
            ),
        )
        .await??;

    Ok(ToolOutput::on(
        json!({
            "chat_id": chat,
            "command_id": accepted.reply.receipt.command_id,
            "status": accepted.reply.status,
            "replayed": accepted.reply.replayed
        }),
        chat,
    )
    .journaled())
}

pub async fn stop_chat(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: StopArgs = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;
    let parent = scope.conversation_id;
    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let (scheduler, active_runs) = (app.submit.scheduler.clone(), app.submit.active_runs.clone());

    app.folder_locks
        .admit_send(
            &app.store,
            chat,
            None,
            write_in_scope_then(
                &app.store,
                &app.mcp,
                scope,
                move |tx| {
                    require_own_child(tx, parent, chat)?;

                    let run = active_run(tx, chat)?
                        .ok_or_else(|| OpError::invalid("nothing is running in that chat"))?;
                    let body = SubmitCommand {
                        expected_run_id: Some(run),
                        ..text_command(
                            CommandId(uuid::Uuid::now_v7()),
                            CommandKind::Interrupt,
                            String::new(),
                        )
                    };

                    let accepted = accept(tx, meta, &adapters, chat, &body)?;

                    record_ok_in(tx, meta, scope, "stop_chat", Some(chat))?;

                    Ok(accepted)
                },
                move |accepted| wake(&accepted.wake, &scheduler, &active_runs),
            ),
        )
        .await??;

    Ok(ToolOutput::on(json!({ "chat_id": chat, "stopping": true }), chat).journaled())
}

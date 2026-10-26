use serde::Deserialize;
use serde_json::{Value, json};
use zenro_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use zenro_contract::ids::CommandId;

use crate::command::submit::accept;
use crate::command::wake::wake;
use crate::mcp::child_turn::active_run;
use crate::mcp::children::require_own_child;
use crate::mcp::failure::McpResult;
use crate::mcp::ids::message_id;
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

fn command(command_id: CommandId, kind: CommandKind, text: String) -> SubmitCommand {
    SubmitCommand {
        command_id,
        kind,
        text,
        settings: CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: None,
        attachments: Vec::new(),
        images_as_files: false,
    }
}

/* a queued message: the child's own mode and approvals still apply */
pub async fn send_message(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: SendArgs = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;

    check_key(&args.key)?;
    check_text("text", &args.text)?;

    let parent = scope.conversation_id;
    let body = command(
        message_id(parent, chat, &args.key),
        CommandKind::QueueNext,
        args.text,
    );
    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let (scheduler, active_runs) = (app.submit.scheduler.clone(), app.submit.active_runs.clone());
    let accepted = app
        .store
        .write_then(
            move |tx| {
                require_own_child(tx, parent, chat)?;

                accept(tx, meta, &adapters, chat, &body)
            },
            move |accepted| wake(&accepted.wake, &scheduler, &active_runs),
        )
        .await?;

    Ok(ToolOutput::on(
        json!({
            "chat_id": chat,
            "command_id": accepted.reply.receipt.command_id,
            "status": accepted.reply.status,
            "replayed": accepted.reply.replayed
        }),
        chat,
    ))
}

/* the child's own interrupt; nothing else about it changes */
pub async fn stop_chat(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: StopArgs = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;
    let parent = scope.conversation_id;
    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let (scheduler, active_runs) = (app.submit.scheduler.clone(), app.submit.active_runs.clone());

    app.store
        .write_then(
            move |tx| {
                require_own_child(tx, parent, chat)?;

                let run = active_run(tx, chat)?
                    .ok_or_else(|| OpError::invalid("nothing is running in that chat"))?;
                let body = SubmitCommand {
                    expected_run_id: Some(run),
                    ..command(
                        CommandId(uuid::Uuid::now_v7()),
                        CommandKind::Interrupt,
                        String::new(),
                    )
                };

                accept(tx, meta, &adapters, chat, &body)
            },
            move |accepted| wake(&accepted.wake, &scheduler, &active_runs),
        )
        .await?;

    Ok(ToolOutput::on(
        json!({ "chat_id": chat, "stopping": true }),
        chat,
    ))
}

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::Instant;
use zenro_contract::ids::ConversationId;

use crate::mcp::child_output::marked;
use crate::mcp::child_turn::{ChildTurn, child_turn, final_text};
use crate::mcp::children::require_own_child;
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{MAX_TEXT_BYTES, parse_args, parse_chat};
use crate::mcp::tool_output::ToolOutput;
use crate::server_app::App;

const DEFAULT_SECONDS: u64 = 600;
const MAX_SECONDS: u64 = 1_800;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    chat_id: String,
    #[serde(default)]
    timeout_seconds: Option<u64>,
}

/* sleeps on the journal head: no polling, no CPU while it waits */
pub async fn wait_for_turn(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;
    let seconds = args.timeout_seconds.unwrap_or(DEFAULT_SECONDS);

    if !(1..=MAX_SECONDS).contains(&seconds) {
        return Err(McpFailure::refused("timeout_seconds is 1 to 1800"));
    }

    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut head = app.store.subscribe_head();
    let mut shutdown = app.shutdown.clone();

    loop {
        /* mark seen before reading, so a write in between wakes us */
        head.borrow_and_update();

        let state = look(app, scope, chat).await?;

        if state != ChildTurn::Working {
            return finish(app, chat, state).await;
        }

        if !app.submit.active_runs.is_active(scope.run_id) {
            return Err(McpFailure::refused("your run ended while you waited"));
        }

        tokio::select! {
            changed = head.changed() => {
                if changed.is_err() {
                    return Err(McpFailure::Failed("Zenro is stopping".to_owned()));
                }
            }
            () = tokio::time::sleep_until(deadline) => {
                return Ok(ToolOutput::on(
                    json!({ "chat_id": chat, "status": "timed_out", "seconds": seconds }),
                    chat,
                ));
            }
            _ = shutdown.wait_for(|stop| *stop) => {
                return Err(McpFailure::Failed("Zenro is stopping".to_owned()));
            }
        }
    }
}

async fn look(app: &App, scope: McpScope, chat: ConversationId) -> McpResult<ChildTurn> {
    let parent = scope.conversation_id;

    Ok(app
        .store
        .read(move |conn| {
            require_own_child(conn, parent, chat)?;

            child_turn(conn, chat)
        })
        .await?)
}

async fn finish(app: &App, chat: ConversationId, state: ChildTurn) -> McpResult<ToolOutput> {
    let value = match state {
        ChildTurn::Working => json!({ "chat_id": chat, "status": "working" }),
        ChildTurn::Idle => json!({ "chat_id": chat, "status": "idle" }),
        ChildTurn::WaitingForPerson(why) => {
            json!({ "chat_id": chat, "status": "waiting_for_person", "why": why })
        }
        ChildTurn::Ended { status, run_id } => {
            let text = app
                .store
                .read(move |conn| final_text(conn, chat, &run_id))
                .await?;
            let (reply, cut) = marked(chat, &text, MAX_TEXT_BYTES);

            json!({ "chat_id": chat, "status": status, "reply": reply, "cut": cut })
        }
    };

    Ok(ToolOutput::on(value, chat))
}

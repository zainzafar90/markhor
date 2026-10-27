use std::time::Duration;

use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};
use zenro_contract::ids::{ConversationId, Seq};

use crate::mcp::attach::require_tools_on;
use crate::mcp::child_output::marked;
use crate::mcp::child_turn::{ChildTurn, child_turn, final_text};
use crate::mcp::children::require_own_child;
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{MAX_TEXT_BYTES, parse_args, parse_chat};
use crate::mcp::tool_output::ToolOutput;
use crate::op_error::OpError;
use crate::server_app::App;

const DEFAULT_SECONDS: u64 = 600;
const MAX_SECONDS: u64 = 1_800;
const RECHECK: Duration = Duration::from_millis(250);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    chat_id: String,
    #[serde(default)]
    timeout_seconds: Option<u64>,
}

pub async fn wait_for_turn(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;
    let seconds = args.timeout_seconds.unwrap_or(DEFAULT_SECONDS);

    if !(1..=MAX_SECONDS).contains(&seconds) {
        return Err(McpFailure::refused("timeout_seconds is 1 to 1800"));
    }

    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut head = app.store.subscribe_head();

    loop {
        /* mark seen first, or a write is missed */
        let mut seen = *head.borrow_and_update();
        let state = look(app, scope, chat).await?;

        if state != ChildTurn::Working {
            return finish(app, chat, state).await;
        }

        if !app.submit.active_runs.is_active(scope.run_id) {
            return Err(McpFailure::refused("your run ended while you waited"));
        }

        if !news(app, scope, chat, deadline, &mut head, &mut seen).await? {
            return Ok(ToolOutput::on(
                json!({ "chat_id": chat, "status": "timed_out", "seconds": seconds }),
                chat,
            ));
        }
    }
}

/* false: deadline; true: new event */
async fn news(
    app: &App,
    scope: McpScope,
    chat: ConversationId,
    deadline: Instant,
    head: &mut watch::Receiver<Seq>,
    seen: &mut Seq,
) -> McpResult<bool> {
    let mut shutdown = app.shutdown.clone();
    let mut switched_off = app.mcp.watch_switch_off();
    let earliest = Instant::now() + RECHECK;

    loop {
        tokio::select! {
            changed = head.changed() => {
                if changed.is_err() {
                    return Err(McpFailure::Failed("Zenro is stopping".to_owned()));
                }
            }
            () = sleep_until(deadline) => return Ok(false),
            _ = switched_off.changed() => return Ok(true),
            _ = shutdown.wait_for(|stop| *stop) => {
                return Err(McpFailure::Failed("Zenro is stopping".to_owned()));
            }
        }

        sleep_until(earliest.min(deadline)).await;

        let since = *seen;
        let now = *head.borrow_and_update();
        let chats = [chat, scope.conversation_id];
        let touched = app
            .store
            .read(move |conn| touched(conn, since, chats))
            .await?;

        *seen = now;

        if touched {
            return Ok(true);
        }
    }
}

fn touched(conn: &Connection, since: Seq, chats: [ConversationId; 2]) -> Result<bool, OpError> {
    let since = i64::try_from(since).map_err(|error| OpError::Persistence(error.to_string()))?;

    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM journal WHERE seq > ?1 AND conversation_id IN (?2, ?3))",
        params![since, chats[0].to_string(), chats[1].to_string()],
        |row| row.get(0),
    )?)
}

async fn look(app: &App, scope: McpScope, chat: ConversationId) -> McpResult<ChildTurn> {
    let parent = scope.conversation_id;
    let sessions = app.mcp.clone();

    Ok(app
        .store
        .read(move |conn| {
            require_tools_on(conn, &sessions, scope)?;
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

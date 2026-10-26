use serde::Deserialize;
use serde_json::{Value, json};

use crate::mcp::child_output::marked;
use crate::mcp::child_turn::{ChildTurn, child_turn, ended_turns, final_text};
use crate::mcp::children::require_own_child;
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_args::{MAX_TEXT_BYTES, parse_args, parse_chat};
use crate::mcp::tool_output::ToolOutput;
use crate::server_app::App;

const MAX_TURNS: u32 = 10;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    chat_id: String,
    #[serde(default)]
    last_turns: Option<u32>,
}

pub async fn read_chat(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;
    let chat = parse_chat(&args.chat_id)?;
    let count = args.last_turns.unwrap_or(1);

    if !(1..=MAX_TURNS).contains(&count) {
        return Err(McpFailure::refused("last_turns is 1 to 10"));
    }

    let parent = scope.conversation_id;
    let (state, turns) = app
        .store
        .read(move |conn| {
            require_own_child(conn, parent, chat)?;

            let mut turns = Vec::new();

            for (status, run_id) in ended_turns(conn, chat, count)? {
                turns.push((status, final_text(conn, chat, &run_id)?));
            }

            Ok((child_turn(conn, chat)?, turns))
        })
        .await?;
    let mut budget = MAX_TEXT_BYTES;
    let mut cut = false;
    let mut shown = Vec::new();

    /* newest first spends the budget; the list reads oldest first */
    for (status, text) in &turns {
        let (block, was_cut) = marked(chat, text, budget);

        budget = budget.saturating_sub(text.len());
        cut |= was_cut;
        shown.push(json!({ "status": status, "reply": block }));
    }

    shown.reverse();

    Ok(ToolOutput::on(
        json!({ "chat_id": chat, "now": describe(&state), "turns": shown, "cut": cut }),
        chat,
    ))
}

pub fn describe(state: &ChildTurn) -> &'static str {
    match state {
        ChildTurn::Working => "working",
        ChildTurn::WaitingForPerson(_) => "waiting_for_person",
        ChildTurn::Ended { .. } | ChildTurn::Idle => "idle",
    }
}

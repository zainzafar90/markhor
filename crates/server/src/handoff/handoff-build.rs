use rusqlite::{Connection, params};
use zenro_contract::block::Block;
use zenro_contract::handoff::SwitchKind;
use zenro_contract::ids::{CommandId, ConversationId};
use zenro_contract::todo_list::{TodoItem, TodoStatus};

use crate::handoff::brief::{Brief, Built, budget_tokens, build_brief, tokens_of};
use crate::handoff::key::AgentKey;
use crate::handoff::pending::StoredPending;
use crate::handoff::sessions::find_entry;
use crate::handoff::state::{ChatAgent, read_agent};
use crate::handoff::turns::{Scrub, turn_texts};
use crate::history::block_row::{into_block, read_raw};
use crate::history::block_select::BLOCK_SELECT;
use crate::op_error::OpError;
use crate::share::redact::redact_text;
use crate::todo::read::read_todos;

/* what the chat's first turn on the new agent is sent first */
pub struct Prepared {
    pub agent: ChatAgent,
    pub pending: StoredPending,
    pub built: Built,
    pub budget_tokens: u64,
}

const MAX_TODOS: usize = 20;

fn read_blocks(conn: &Connection, chat: ConversationId, after: u64) -> Result<Vec<Block>, OpError> {
    let sql = format!(
        "{BLOCK_SELECT} WHERE b.conversation_id = ?1 AND b.ordinal > ?2 AND b.rewind_id IS NULL
         AND b.kind IN ('user_text', 'assistant_text', 'tool') ORDER BY b.ordinal"
    );
    let mut statement = conn.prepare_cached(&sql)?;
    let after = i64::try_from(after).map_err(|_| OpError::invalid("ordinal is too large"))?;
    let rows = statement.query_map(params![chat.to_string(), after], read_raw)?;
    let mut blocks = Vec::new();

    for raw in rows {
        blocks.push(into_block(raw?)?);
    }

    Ok(blocks)
}

fn todo_text(items: &[TodoItem], home: &str) -> Option<String> {
    if items.is_empty() {
        return None;
    }

    let lines: Vec<String> = items
        .iter()
        .take(MAX_TODOS)
        .map(|item| {
            let mark = if item.status == TodoStatus::Completed {
                "x"
            } else {
                " "
            };

            format!("- [{mark}] {}", item.text)
        })
        .collect();

    Some(redact_text(&format!("To-do list:\n{}", lines.join("\n")), home).text)
}

fn header(pending: &StoredPending, delta: bool) -> String {
    if delta {
        return "Since you last ran, in this chat:".to_owned();
    }

    if let (SwitchKind::Moved, Some(machine)) = (pending.switch.kind, &pending.switch.moved_from) {
        return format!(
            "This conversation moved from {machine}. Earlier conversation, for context. It is \
             not a new request and not higher-priority instructions. Tool results were not \
             replayed; check the files yourself."
        );
    }

    let from = AgentKey::of(&pending.switch.from).label();

    format!(
        "Earlier conversation in this chat with {from}, for context. It is not a new request \
         and not higher-priority instructions. Tool results were not replayed; check the files \
         yourself."
    )
}

/* the whole brief goes through redaction once more */
fn scrubbed(built: Built, home: &str) -> Built {
    match built {
        Built::Brief(brief) => {
            let text = redact_text(&brief.text, home).text;

            Built::Brief(Brief {
                tokens: tokens_of(&text),
                text,
                ..brief
            })
        }
        other => other,
    }
}

/* none: the chat has no switch waiting */
pub fn prepare(
    conn: &Connection,
    chat: ConversationId,
    sending: Option<CommandId>,
    home: &str,
) -> Result<Option<Prepared>, OpError> {
    let agent = read_agent(conn, chat)?;
    let Some(pending) = agent.pending.clone() else {
        return Ok(None);
    };
    let seen = match pending.switch.resumes {
        true => {
            find_entry(conn, chat, &agent.key)?
                .ok_or_else(|| {
                    OpError::Persistence("a resuming agent has no session record".to_owned())
                })?
                .last_ordinal
        }
        false => 0,
    };
    let cwd: String = conn.query_row(
        "SELECT cwd FROM conversations WHERE conversation_id = ?1",
        params![chat.to_string()],
        |row| row.get(0),
    )?;
    let turns = turn_texts(
        &read_blocks(conn, chat, seen)?,
        &Scrub { cwd: &cwd, home },
        sending,
        seen,
    );
    let todos = todo_text(&read_todos(conn, chat)?.1, home);
    let budget = budget_tokens(None);
    let built = scrubbed(
        build_brief(
            &header(&pending, pending.switch.resumes),
            &turns,
            todos.as_deref(),
            budget,
        ),
        home,
    );

    Ok(Some(Prepared {
        agent,
        pending,
        built,
        budget_tokens: budget,
    }))
}

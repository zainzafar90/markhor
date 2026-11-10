use std::path::PathBuf;

use clap::Args;
use rusqlite::{Connection, OptionalExtension};

use crate::conversation::status::{STATUS_COLUMNS, StatusColumns, summarize_status};
use crate::maintenance::list::{encode, open};
use crate::maintenance::show_text::{ChatDetail, Message, WorktreeLine, chat_text, worktrees_text};
use crate::serve_cli::resolve_data_dir;

const DEFAULT_MESSAGES: u32 = 10;
const MAX_MESSAGES: u32 = 200;
const MESSAGE_CHARS: usize = 4000;

#[derive(Debug, Args)]
pub struct ChatArgs {
    #[arg(help = "Chat id from markhor chats")]
    pub id: String,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, default_value_t = DEFAULT_MESSAGES, help = "Latest messages to show, 1 to 200")]
    pub messages: u32,
    #[arg(long, help = "Print one JSON object")]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct WorktreesArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Print one JSON array")]
    pub json: bool,
}

fn read_messages(conn: &Connection, id: &str, limit: u32) -> Result<Vec<Message>, String> {
    let failed = |error: rusqlite::Error| format!("cannot read messages: {error}");
    let mut statement = conn
        .prepare(
            "SELECT kind, text FROM blocks
             WHERE conversation_id = ?1 AND kind IN ('user_text', 'assistant_text')
               AND rewind_id IS NULL
             ORDER BY ordinal DESC LIMIT ?2",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map(rusqlite::params![id, limit], |row| {
            let kind: String = row.get(0)?;
            let text: Option<String> = row.get(1)?;

            Ok(Message {
                role: kind.trim_end_matches("_text").to_owned(),
                text: text
                    .unwrap_or_default()
                    .chars()
                    .take(MESSAGE_CHARS)
                    .collect(),
            })
        })
        .map_err(failed)?;
    let mut messages: Vec<Message> = rows.collect::<Result<_, _>>().map_err(failed)?;

    messages.reverse();

    Ok(messages)
}

pub fn read_chat(conn: &Connection, id: &str, limit: u32) -> Result<ChatDetail, String> {
    let sql = format!(
        "SELECT c.title, c.harness, {STATUS_COLUMNS}, c.queue_paused_reason IS NOT NULL
         FROM conversations c WHERE c.conversation_id = ?1"
    );
    let failed = |error: rusqlite::Error| format!("cannot read chat: {error}");
    let found = conn
        .query_row(&sql, [id], |row| {
            let columns = StatusColumns::read(row, 2)?;
            let state = summarize_status(&columns.facts(row.get(7)?));

            Ok((
                row.get(0)?,
                row.get(1)?,
                format!("{state:?}").to_lowercase(),
            ))
        })
        .optional()
        .map_err(failed)?;
    let Some((title, agent, state)) = found else {
        return Err(format!("no chat {id}"));
    };

    Ok(ChatDetail {
        id: id.to_owned(),
        title,
        agent,
        state,
        messages: read_messages(conn, id, limit)?,
    })
}

pub fn read_worktrees(conn: &Connection) -> Result<Vec<WorktreeLine>, String> {
    let failed = |error: rusqlite::Error| format!("cannot list worktrees: {error}");
    let mut statement = conn
        .prepare(
            "SELECT worktree_id, branch, state, path, conversation_id FROM worktrees
             WHERE state <> 'removed' ORDER BY created_at DESC",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map([], |row| {
            Ok(WorktreeLine {
                id: row.get(0)?,
                branch: row.get(1)?,
                state: row.get(2)?,
                path: row.get(3)?,
                chat: row.get(4)?,
            })
        })
        .map_err(failed)?;

    rows.collect::<Result<_, _>>().map_err(failed)
}

pub fn run_chat(args: ChatArgs) -> Result<String, String> {
    if !(1..=MAX_MESSAGES).contains(&args.messages) {
        return Err(format!("--messages must be 1 to {MAX_MESSAGES}"));
    }

    let conn = open(&resolve_data_dir(args.data_dir)?)?;
    let chat = read_chat(&conn, &args.id, args.messages)?;

    match args.json {
        true => serde_json::to_string_pretty(&chat)
            .map_err(|error| format!("cannot encode the chat: {error}")),
        false => Ok(chat_text(&chat)),
    }
}

pub fn run_worktrees(args: WorktreesArgs) -> Result<String, String> {
    let conn = open(&resolve_data_dir(args.data_dir)?)?;
    let worktrees = read_worktrees(&conn)?;

    match args.json {
        true => encode(&worktrees),
        false => Ok(worktrees_text(&worktrees)),
    }
}

#[cfg(test)]
#[path = "maintenance-show-read-tests.rs"]
mod read_tests;

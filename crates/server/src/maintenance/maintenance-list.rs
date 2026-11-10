use std::path::{Path, PathBuf};

use clap::Args;
use rusqlite::Connection;
use serde::Serialize;

use crate::conversation::status::{STATUS_COLUMNS, StatusColumns, summarize_status};
use crate::maintenance::list_text::{ChatLine, ProjectLine, chats_text, projects_text};
use crate::serve_cli::resolve_data_dir;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, read_only_flags};

const DEFAULT_LIMIT: u32 = 25;
const MAX_LIMIT: u32 = 500;

#[derive(Debug, Args)]
pub struct ChatsArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, default_value_t = DEFAULT_LIMIT, help = "Most recent chats to show, 1 to 500")]
    pub limit: u32,
    #[arg(long, help = "Print one JSON array")]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct ProjectsArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Print one JSON array")]
    pub json: bool,
}

pub(super) fn open(data_dir: &Path) -> Result<Connection, String> {
    let path = data_dir.join(DATABASE_FILE);

    if !path.is_file() {
        return Err(format!("no store at {}", path.display()));
    }

    Connection::open_with_flags(&path, read_only_flags())
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| format!("cannot open {}: {error}", path.display()))
}

pub(super) fn encode<T: Serialize>(lines: &[T]) -> Result<String, String> {
    serde_json::to_string_pretty(lines).map_err(|error| format!("cannot encode the list: {error}"))
}

pub fn read_chats(conn: &Connection, limit: u32) -> Result<Vec<ChatLine>, String> {
    let sql = format!(
        "SELECT c.conversation_id, c.title, c.harness, {STATUS_COLUMNS},
                c.queue_paused_reason IS NOT NULL
         FROM conversations c WHERE c.archived_at IS NULL
         ORDER BY c.last_activity_at DESC LIMIT ?1"
    );
    let failed = |error: rusqlite::Error| format!("cannot list chats: {error}");
    let mut statement = conn.prepare(&sql).map_err(failed)?;
    let rows = statement
        .query_map([limit], |row| {
            let columns = StatusColumns::read(row, 3)?;
            let state = summarize_status(&columns.facts(row.get(8)?));

            Ok(ChatLine {
                id: row.get(0)?,
                title: row.get(1)?,
                agent: row.get(2)?,
                state: format!("{state:?}").to_lowercase(),
            })
        })
        .map_err(failed)?;

    rows.collect::<Result<_, _>>().map_err(failed)
}

pub fn read_projects(conn: &Connection) -> Result<Vec<ProjectLine>, String> {
    let failed = |error: rusqlite::Error| format!("cannot list projects: {error}");
    let mut statement = conn
        .prepare(
            "SELECT project_id, name, path FROM projects
             WHERE removed_at IS NULL ORDER BY last_active_at DESC",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map([], |row| {
            Ok(ProjectLine {
                id: row.get(0)?,
                name: row.get(1)?,
                path: row.get(2)?,
            })
        })
        .map_err(failed)?;

    rows.collect::<Result<_, _>>().map_err(failed)
}

pub fn run_chats(args: ChatsArgs) -> Result<String, String> {
    if !(1..=MAX_LIMIT).contains(&args.limit) {
        return Err(format!("--limit must be 1 to {MAX_LIMIT}"));
    }

    let conn = open(&resolve_data_dir(args.data_dir)?)?;
    let chats = read_chats(&conn, args.limit)?;

    match args.json {
        true => encode(&chats),
        false => Ok(chats_text(&chats)),
    }
}

pub fn run_projects(args: ProjectsArgs) -> Result<String, String> {
    let conn = open(&resolve_data_dir(args.data_dir)?)?;
    let projects = read_projects(&conn)?;

    match args.json {
        true => encode(&projects),
        false => Ok(projects_text(&projects)),
    }
}

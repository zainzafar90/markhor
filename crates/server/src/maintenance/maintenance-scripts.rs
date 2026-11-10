use std::path::PathBuf;

use clap::Args;
use rusqlite::Connection;
use serde::Serialize;

use crate::maintenance::list::{encode, open};
use crate::maintenance::list_text::table;
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Args)]
pub struct ScriptsArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Only this project id")]
    pub project: Option<String>,
    #[arg(long, help = "Print one JSON array")]
    pub json: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ScriptLine {
    pub project: String,
    pub name: String,
    pub command: String,
    pub timeout_secs: u64,
}

pub fn read_scripts(conn: &Connection, project: Option<&str>) -> Result<Vec<ScriptLine>, String> {
    let failed = |error: rusqlite::Error| format!("cannot list scripts: {error}");
    let mut statement = conn
        .prepare(
            "SELECT project_id, name, command, timeout_secs FROM project_scripts
             WHERE ?1 IS NULL OR project_id = ?1 ORDER BY project_id, position",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map([project], |row| {
            Ok(ScriptLine {
                project: row.get(0)?,
                name: row.get(1)?,
                command: row.get(2)?,
                timeout_secs: row.get(3)?,
            })
        })
        .map_err(failed)?;

    rows.collect::<Result<_, _>>().map_err(failed)
}

pub fn scripts_text(scripts: &[ScriptLine]) -> String {
    if scripts.is_empty() {
        return "no scripts".to_owned();
    }

    let rows = scripts
        .iter()
        .map(|s| {
            vec![
                s.project.clone(),
                s.name.clone(),
                format!("{}s", s.timeout_secs),
                s.command.clone(),
            ]
        })
        .collect();

    table(&["PROJECT", "NAME", "TIMEOUT", "COMMAND"], rows)
}

pub fn run_scripts(args: ScriptsArgs) -> Result<String, String> {
    if args
        .project
        .as_deref()
        .is_some_and(|id| id.trim().is_empty())
    {
        return Err("--project must not be empty".to_owned());
    }

    let conn = open(&resolve_data_dir(args.data_dir)?)?;
    let scripts = read_scripts(&conn, args.project.as_deref())?;

    match args.json {
        true => encode(&scripts),
        false => Ok(scripts_text(&scripts)),
    }
}

#[cfg(test)]
#[path = "maintenance-scripts-tests.rs"]
mod tests;

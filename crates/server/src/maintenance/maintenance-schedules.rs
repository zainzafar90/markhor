use std::path::PathBuf;

use clap::Args;
use rusqlite::Connection;
use serde::Serialize;

use crate::maintenance::list::{encode, open};
use crate::maintenance::list_text::table;
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Args)]
pub struct SchedulesArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Print one JSON array")]
    pub json: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ScheduleLine {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub next_due_utc: Option<String>,
    pub paused_reason: Option<String>,
}

pub fn read_schedules(conn: &Connection) -> Result<Vec<ScheduleLine>, String> {
    let failed = |error: rusqlite::Error| format!("cannot list schedules: {error}");
    let mut statement = conn
        .prepare(
            "SELECT task_id, name, enabled, datetime(next_due_at, 'unixepoch'), paused_reason
             FROM schedule_tasks ORDER BY enabled DESC, next_due_at IS NULL, next_due_at, name",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map([], |row| {
            Ok(ScheduleLine {
                id: row.get(0)?,
                name: row.get(1)?,
                enabled: row.get(2)?,
                next_due_utc: row.get(3)?,
                paused_reason: row.get(4)?,
            })
        })
        .map_err(failed)?;

    rows.collect::<Result<_, _>>().map_err(failed)
}

pub fn schedules_text(schedules: &[ScheduleLine]) -> String {
    if schedules.is_empty() {
        return "no schedules".to_owned();
    }

    let dash = |value: &Option<String>| value.clone().unwrap_or_else(|| "-".to_owned());
    let rows = schedules
        .iter()
        .map(|s| {
            vec![
                s.id.clone(),
                s.name.clone(),
                if s.enabled { "on" } else { "off" }.to_owned(),
                dash(&s.next_due_utc),
                dash(&s.paused_reason),
            ]
        })
        .collect();

    table(&["ID", "NAME", "ON", "NEXT DUE (UTC)", "PAUSED"], rows)
}

pub fn run_schedules(args: SchedulesArgs) -> Result<String, String> {
    let conn = open(&resolve_data_dir(args.data_dir)?)?;
    let schedules = read_schedules(&conn)?;

    match args.json {
        true => encode(&schedules),
        false => Ok(schedules_text(&schedules)),
    }
}

#[cfg(test)]
#[path = "maintenance-schedules-tests.rs"]
mod tests;

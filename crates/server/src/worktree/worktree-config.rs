use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::ProjectId;
use zenro_contract::worktree_settings::WorktreeSettings;

use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::worktree::branch_name::DEFAULT_PREFIX;

const PREFIX: &str = "branch_prefix";
const ROOT: &str = "root";
const PREVIOUS: &str = "previous_roots";
const AFTER_MERGE: &str = "cleanup_after_merge";
const IDLE_DAYS: &str = "idle_days";

/* what create and removal need: prefix and roots */
#[derive(Debug, Clone, Default)]
pub struct WorktreeConfig {
    pub prefix: Option<String>,
    pub root: Option<PathBuf>,
    pub previous_roots: Vec<PathBuf>,
}

impl WorktreeConfig {
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or(DEFAULT_PREFIX)
    }
}

pub fn get(conn: &Connection, key: &str) -> Result<Option<String>, OpError> {
    Ok(conn
        .query_row(
            "SELECT value FROM worktree_settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn put(conn: &Connection, key: &str, value: Option<&str>) -> Result<(), OpError> {
    match value {
        Some(value) => conn.execute(
            "INSERT INTO worktree_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?,
        None => conn.execute("DELETE FROM worktree_settings WHERE key = ?1", params![key])?,
    };

    Ok(())
}

fn list_of(conn: &Connection, key: &str) -> Result<Vec<String>, OpError> {
    let Some(text) = get(conn, key)? else {
        return Ok(Vec::new());
    };

    serde_json::from_str(&text)
        .map_err(|error| OpError::Persistence(format!("worktree setting {key}: {error}")))
}

pub fn load_config(conn: &Connection) -> Result<WorktreeConfig, OpError> {
    Ok(WorktreeConfig {
        prefix: get(conn, PREFIX)?,
        root: get(conn, ROOT)?.map(PathBuf::from),
        previous_roots: list_of(conn, PREVIOUS)?
            .into_iter()
            .map(PathBuf::from)
            .collect(),
    })
}

pub fn load_settings(
    conn: &Connection,
    meta: EnvironmentMeta,
) -> Result<WorktreeSettings, OpError> {
    let config = load_config(conn)?;
    let idle = get(conn, IDLE_DAYS)?.and_then(|text| text.parse::<u32>().ok());

    Ok(WorktreeSettings {
        environment_id: meta.environment_id,
        worktree_branch_prefix: config.prefix().to_owned(),
        worktrees_root: get(conn, ROOT)?,
        previous_roots: list_of(conn, PREVIOUS)?,
        cleanup_after_merge: get(conn, AFTER_MERGE)?.is_none_or(|text| text != "0"),
        idle_days: idle,
    })
}

pub struct Rules {
    pub after_merge: bool,
    pub idle_days: Option<u32>,
}

pub fn load_rules(conn: &Connection) -> Result<Rules, OpError> {
    Ok(Rules {
        after_merge: get(conn, AFTER_MERGE)?.is_none_or(|text| text != "0"),
        idle_days: get(conn, IDLE_DAYS)?.and_then(|text| text.parse().ok()),
    })
}

pub fn store_prefix(conn: &Connection, prefix: &str) -> Result<(), OpError> {
    put(conn, PREFIX, (!prefix.is_empty()).then_some(prefix))
}

pub fn store_after_merge(conn: &Connection, on: bool) -> Result<(), OpError> {
    put(conn, AFTER_MERGE, Some(if on { "1" } else { "0" }))
}

pub fn store_idle_days(conn: &Connection, days: u32) -> Result<(), OpError> {
    put(
        conn,
        IDLE_DAYS,
        (days > 0).then(|| days.to_string()).as_deref(),
    )
}

/* the old root is remembered so its worktrees stay managed */
pub fn store_root(conn: &Connection, root: Option<&str>) -> Result<(), OpError> {
    let current = get(conn, ROOT)?;

    if current.as_deref() == root {
        return Ok(());
    }

    if let Some(old) = current {
        let mut previous = list_of(conn, PREVIOUS)?;

        if !previous.contains(&old) {
            previous.push(old);
        }

        let text = serde_json::to_string(&previous)
            .map_err(|error| OpError::Persistence(format!("previous roots: {error}")))?;

        put(conn, PREVIOUS, Some(&text))?;
    }

    put(conn, ROOT, root)
}

fn copy_key(project: ProjectId) -> String {
    format!("env_copy:{project}")
}

pub fn env_copy_of(conn: &Connection, project: ProjectId) -> Result<Vec<String>, OpError> {
    list_of(conn, &copy_key(project))
}

pub fn store_env_copy(
    conn: &Connection,
    project: ProjectId,
    paths: &[String],
) -> Result<(), OpError> {
    let text = serde_json::to_string(paths)
        .map_err(|error| OpError::Persistence(format!("env copy list: {error}")))?;

    put(conn, &copy_key(project), Some(&text))
}

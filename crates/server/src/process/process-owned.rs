use rusqlite::{Connection, params};

use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    Terminal,
    /* shared server or updater key */
    Shared(String),
    Script(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedProcess {
    pub process_group: u32,
    pub start_marker: String,
    pub owner: Owner,
}

impl Owner {
    fn columns(&self) -> (&'static str, Option<&str>) {
        match self {
            Self::Terminal => ("terminal", None),
            Self::Shared(key) => ("shared", Some(key)),
            Self::Script(run_id) => ("script", Some(run_id)),
        }
    }

    fn from_columns(kind: &str, owner: Option<String>) -> Result<Self, OpError> {
        match (kind, owner) {
            ("terminal", None) => Ok(Self::Terminal),
            ("shared", Some(key)) => Ok(Self::Shared(key)),
            ("script", Some(run_id)) => Ok(Self::Script(run_id)),
            (kind, _) => Err(OpError::Persistence(format!(
                "owned process row has an unknown kind {kind}"
            ))),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Terminal => "terminal shell".to_owned(),
            Self::Shared(key) => format!("shared {key} server"),
            Self::Script(_) => "script run".to_owned(),
        }
    }

    /* members may outlive their leader */
    pub fn confirms_members(&self) -> bool {
        !matches!(self, Self::Terminal)
    }
}

/* one row per process, never replaced */
pub fn record_owned(
    conn: &Connection,
    group: u32,
    marker: &str,
    owner: &Owner,
) -> Result<(), OpError> {
    let (kind, owner) = owner.columns();

    conn.execute(
        "INSERT INTO owned_processes (process_group, start_marker, kind, owner)
         VALUES (?1, ?2, ?3, ?4) ON CONFLICT (process_group, start_marker) DO NOTHING",
        params![group, marker, kind, owner],
    )?;

    Ok(())
}

pub fn owned_processes(conn: &Connection) -> Result<Vec<OwnedProcess>, OpError> {
    let mut statement = conn.prepare(
        "SELECT process_group, start_marker, kind, owner FROM owned_processes
         ORDER BY process_group, start_marker",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get::<_, String>(2)?,
                row.get(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    rows.into_iter()
        .map(|(process_group, start_marker, kind, owner)| {
            Ok(OwnedProcess {
                process_group,
                start_marker,
                owner: Owner::from_columns(&kind, owner)?,
            })
        })
        .collect()
}

/* never a newer server's reused-group row */
pub fn forget_owned(conn: &Connection, group: u32, marker: &str) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM owned_processes WHERE process_group = ?1 AND start_marker = ?2",
        params![group, marker],
    )?;

    Ok(())
}

#[cfg(test)]
#[path = "process-owned-tests.rs"]
mod tests;

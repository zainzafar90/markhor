use rusqlite::{Connection, params};
use zenro_contract::ids::ConversationId;
use zenro_contract::warm::{WarmCap, WarmChatsSettings};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarmProcess {
    pub conversation_id: ConversationId,
    pub process_group: u32,
    pub start_marker: String,
}

pub fn read_settings(conn: &Connection) -> Result<WarmChatsSettings, OpError> {
    let (enabled, cap): (String, String) = conn.query_row(
        "SELECT warm_chats, warm_cap FROM server_settings WHERE singleton = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let cap = WarmCap::parse(&cap)
        .ok_or_else(|| OpError::Persistence(format!("stored warm cap {cap:?} is unknown")))?;

    Ok(WarmChatsSettings {
        enabled: enabled == "on",
        cap,
    })
}

pub fn write_settings(conn: &Connection, settings: WarmChatsSettings) -> Result<(), OpError> {
    let enabled = if settings.enabled { "on" } else { "off" };

    conn.execute(
        "UPDATE server_settings SET warm_chats = ?1, warm_cap = ?2 WHERE singleton = 1",
        params![enabled, settings.cap.as_str()],
    )?;

    Ok(())
}

pub fn record_warm(conn: &Connection, process: &WarmProcess) -> Result<(), OpError> {
    conn.execute(
        "INSERT OR REPLACE INTO warm_processes (conversation_id, process_group, start_marker)
         VALUES (?1, ?2, ?3)",
        params![
            process.conversation_id.to_string(),
            process.process_group,
            process.start_marker
        ],
    )?;

    Ok(())
}

pub fn forget_warm(conn: &Connection, conversation_id: ConversationId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM warm_processes WHERE conversation_id = ?1",
        params![conversation_id.to_string()],
    )?;

    Ok(())
}

pub fn forget_all_warm(conn: &Connection) -> Result<(), OpError> {
    conn.execute("DELETE FROM warm_processes", [])?;

    Ok(())
}

pub fn warm_processes(conn: &Connection) -> Result<Vec<WarmProcess>, OpError> {
    let mut statement = conn.prepare(
        "SELECT conversation_id, process_group, start_marker FROM warm_processes
         ORDER BY conversation_id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, u32>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut parked = Vec::new();

    for row in rows {
        let (conversation_id, process_group, start_marker) = row?;

        parked.push(WarmProcess {
            conversation_id: ConversationId(parse_uuid(&conversation_id)?),
            process_group,
            start_marker,
        });
    }

    Ok(parked)
}

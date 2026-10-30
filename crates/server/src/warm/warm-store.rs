use markhor_contract::ids::ConversationId;
use markhor_contract::warm::{WarmCap, WarmChatsSettings};
use rusqlite::{Connection, params};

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

/* never a replacement's row */
pub fn forget_warm(conn: &Connection, process: &WarmProcess) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM warm_processes
         WHERE conversation_id = ?1 AND process_group = ?2 AND start_marker = ?3",
        params![
            process.conversation_id.to_string(),
            process.process_group,
            process.start_marker
        ],
    )?;

    Ok(())
}

pub fn is_archived(conn: &Connection, conversation_id: ConversationId) -> Result<bool, OpError> {
    let archived = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM conversations
         WHERE conversation_id = ?1 AND archived_at IS NOT NULL)",
        params![conversation_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(archived)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::schema_warm::WARM_DDL;

    #[test]
    fn forgetting_an_older_agent_never_erases_its_replacements_row() {
        let conn = Connection::open_in_memory().unwrap();
        let conversation_id = ConversationId::new_v7();
        let process = |group: u32| WarmProcess {
            conversation_id,
            process_group: group,
            start_marker: format!("started {group}"),
        };

        conn.execute_batch("CREATE TABLE conversations (conversation_id TEXT PRIMARY KEY);")
            .unwrap();
        conn.execute_batch(WARM_DDL).unwrap();
        conn.execute(
            "INSERT INTO conversations VALUES (?1)",
            [conversation_id.to_string()],
        )
        .unwrap();
        record_warm(&conn, &process(41)).unwrap();
        record_warm(&conn, &process(42)).unwrap();
        forget_warm(&conn, &process(41)).unwrap();

        assert_eq!(warm_processes(&conn).unwrap(), vec![process(42)]);
    }
}

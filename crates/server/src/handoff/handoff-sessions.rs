use markhor_contract::ids::{ConversationId, NativeSessionId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::key::AgentKey;
use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

/* an agent's own native session in one chat */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEntry {
    pub native_session_id: NativeSessionId,
    /* the newest ordinal that session has seen */
    pub last_ordinal: u64,
    /* it saw a turn that was rewound away */
    pub stale: bool,
}

pub fn find_entry(
    conn: &Connection,
    chat: ConversationId,
    key: &AgentKey,
) -> Result<Option<SessionEntry>, OpError> {
    let raw: Option<(String, i64, bool)> = conn
        .query_row(
            "SELECT native_session_id, last_ordinal, stale FROM chat_sessions
             WHERE conversation_id = ?1 AND harness = ?2 AND acp_agent = ?3
               AND account_id = ?4",
            params![
                chat.to_string(),
                key.harness.as_str(),
                key.acp_column(),
                key.account_column()
            ],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    raw.map(|(native, last, stale)| {
        Ok(SessionEntry {
            native_session_id: NativeSessionId(native),
            last_ordinal: to_u64(last)?,
            stale,
        })
    })
    .transpose()
}

/* the current agent holds this session; what it saw waits for delivery */
pub fn record_started(
    conn: &Connection,
    chat: ConversationId,
    session: &NativeSessionId,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO chat_sessions (conversation_id, harness, acp_agent, account_id,
             native_session_id, last_ordinal, stale)
         SELECT conversation_id, harness, COALESCE(acp_agent, ''), COALESCE(account_id, ''), ?2,
             0, 0
         FROM conversations WHERE conversation_id = ?1
         ON CONFLICT (conversation_id, harness, acp_agent, account_id) DO UPDATE SET
             last_ordinal = CASE WHEN chat_sessions.native_session_id = excluded.native_session_id
                 THEN chat_sessions.last_ordinal ELSE 0 END,
             native_session_id = excluded.native_session_id, stale = 0",
        params![chat.to_string(), session.0],
    )?;

    Ok(())
}

/* a finished turn: the current agent has seen everything so far */
pub fn record_seen(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE chat_sessions SET last_ordinal =
             (SELECT next_ordinal - 1 FROM conversations WHERE conversation_id = ?1)
         WHERE conversation_id = ?1
           AND (harness, acp_agent, account_id) = (
               SELECT harness, COALESCE(acp_agent, ''), COALESCE(account_id, '')
               FROM conversations WHERE conversation_id = ?1)",
        params![chat.to_string()],
    )?;

    Ok(())
}

/* a late run: its own session saw up to its prompt, not the turns after it;
a fresh session of the same agent is another session and stays put */
pub fn record_seen_through(
    conn: &Connection,
    chat: ConversationId,
    (key, sessions): (&AgentKey, &[String]),
    ordinal: i64,
) -> Result<(), OpError> {
    for session in sessions {
        conn.execute(
            "UPDATE chat_sessions SET last_ordinal = MAX(last_ordinal, ?2)
             WHERE conversation_id = ?1 AND harness = ?3 AND acp_agent = ?4
               AND account_id = ?5 AND native_session_id = ?6",
            params![
                chat.to_string(),
                ordinal,
                key.harness.as_str(),
                key.acp_column(),
                key.account_column(),
                session
            ],
        )?;
    }

    Ok(())
}

/* other agents that saw the rewound turns start fresh next time */
pub fn mark_stale(
    conn: &Connection,
    chat: ConversationId,
    from_ordinal: u64,
    keep: &AgentKey,
) -> Result<Vec<AgentKey>, OpError> {
    let mut statement = conn.prepare_cached(
        "UPDATE chat_sessions SET stale = 1
         WHERE conversation_id = ?1 AND stale = 0 AND last_ordinal >= ?2
           AND NOT (harness = ?3 AND acp_agent = ?4 AND account_id = ?5)
         RETURNING harness, acp_agent, account_id",
    )?;

    let rows = statement.query_map(
        params![
            chat.to_string(),
            to_i64(from_ordinal)?,
            keep.harness.as_str(),
            keep.acp_column(),
            keep.account_column()
        ],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    )?;

    let mut marked = Vec::new();

    for row in rows {
        let (harness, acp, account) = row?;

        marked.push(AgentKey::from_columns(
            &harness,
            (!acp.is_empty()).then_some(acp),
            Some(account),
        )?);
    }

    Ok(marked)
}

pub fn unmark_stale(
    conn: &Connection,
    chat: ConversationId,
    keys: &[AgentKey],
) -> Result<(), OpError> {
    for key in keys {
        conn.execute(
            "UPDATE chat_sessions SET stale = 0
             WHERE conversation_id = ?1 AND harness = ?2 AND acp_agent = ?3
               AND account_id = ?4",
            params![
                chat.to_string(),
                key.harness.as_str(),
                key.acp_column(),
                key.account_column()
            ],
        )?;
    }

    Ok(())
}

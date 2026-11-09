use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

/* codex learns its id only after the first start */
fn resolves_identity_late(harness: Harness) -> bool {
    matches!(harness, Harness::Codex | Harness::Fake)
}

/* one owner per agent session; a stale owner is replaced */
pub fn claim_session(
    conn: &Connection,
    chat: ConversationId,
    harness: &str,
    native: &str,
) -> Result<Option<ConversationId>, OpError> {
    conn.execute(
        "INSERT INTO native_session_owners (harness, native_session_id, conversation_id)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (harness, native_session_id) DO UPDATE
         SET conversation_id = excluded.conversation_id
         WHERE NOT EXISTS (
             SELECT 1 FROM conversations c
             WHERE c.conversation_id = native_session_owners.conversation_id
               AND (c.resume_session_id = excluded.native_session_id
                    OR c.native_session_id = excluded.native_session_id))",
        params![harness, native, chat.to_string()],
    )?;

    let owner: String = conn.query_row(
        "SELECT conversation_id FROM native_session_owners
         WHERE harness = ?1 AND native_session_id = ?2",
        params![harness, native],
        |row| row.get(0),
    )?;
    let owner = ConversationId(parse_uuid(&owner)?);

    Ok((owner != chat).then_some(owner))
}

/* the first start owns its id, or says who does */
pub fn claim_first_start(
    conn: &Connection,
    chat: ConversationId,
    native: &str,
) -> Result<(), OpError> {
    let harness: Option<Option<String>> = conn
        .query_row(
            "SELECT harness FROM conversations WHERE conversation_id = ?1",
            params![chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    let Some(Some(harness)) = harness else {
        return Ok(());
    };

    if let Some(owner) = claim_session(conn, chat, &harness, native)? {
        tracing::warn!(chat = %chat, owner = %owner, "agent session already owned");
    }

    Ok(())
}

/* a chat mid first start may be this session */
pub fn refuse_while_unresolved(conn: &Connection, harness: Harness) -> Result<(), OpError> {
    if !resolves_identity_late(harness) {
        return Ok(());
    }

    let waiting: bool = conn.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM command_states s
             JOIN conversations c ON c.conversation_id = s.conversation_id
             WHERE s.status IN ('dispatching', 'running') AND c.harness = ?1
               AND c.resume_session_id IS NULL)",
        params![harness.as_str()],
        |row| row.get(0),
    )?;

    if waiting {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "a chat is still starting; import after it settles",
        ));
    }

    Ok(())
}

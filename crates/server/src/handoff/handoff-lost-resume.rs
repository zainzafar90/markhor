use markhor_contract::event::Event;
use markhor_contract::handoff::{AgentSwitched, PendingSwitch, SwitchKind, SwitchSession};
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, params};

use crate::handoff::apply::apply_switched;
use crate::handoff::state::read_agent;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::process::record::clear_process;
use crate::store::open::EnvironmentMeta;

const SHARED_TEXT: &str =
    "The agent's session is also used by another chat, so Markhor will not replace it.";

/* another chat holds thread; loss not ours */
fn refuse_if_shared(
    conn: &Connection,
    chat: ConversationId,
    lost: &NativeSessionId,
) -> Result<(), OpError> {
    let shared: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM conversations WHERE conversation_id <> ?1
                        AND (native_session_id = ?2 OR resume_session_id = ?2))
             OR EXISTS (SELECT 1 FROM chat_sessions WHERE conversation_id <> ?1
                        AND native_session_id = ?2)",
        params![chat.to_string(), lost.0],
        |row| row.get(0),
    )?;

    match shared {
        true => Err(OpError::rejected(ErrorCode::Unsupported, SHARED_TEXT)),
        false => Ok(()),
    }
}

/* resume proven gone: fresh session, next send briefs */
pub fn restart_after_lost_resume(
    conn: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
    run: RunId,
    lost: &NativeSessionId,
) -> Result<NativeSessionId, OpError> {
    refuse_if_shared(conn, chat, lost)?;

    let agent = read_agent(conn, chat)?;
    let (from, from_controls) = agent.baseline();
    let session = NativeSessionId(uuid::Uuid::now_v7().to_string());
    let switched = AgentSwitched {
        agent: agent.agent_ref(),
        controls: agent.controls.clone(),
        session: SwitchSession {
            native_session_id: session.clone(),
            resume_session_id: None,
        },
        pending: Some(PendingSwitch {
            from,
            from_controls,
            kind: SwitchKind::StartedFresh,
            resumes: false,
            mode_note: None,
            moved_from: None,
        }),
    };

    apply_switched(conn, chat, &switched)?;
    /* first attempt's process gone; retry records own */
    clear_process(conn, run)?;
    conn.execute(
        "INSERT INTO run_retries (run_id, recovery_session_id, resume) VALUES (?1, ?2, 0)
         ON CONFLICT (run_id) DO NOTHING",
        params![run.to_string(), session.0],
    )?;

    let event = NewEvent {
        conversation_id: chat,
        run_id: None,
        command_id: None,
        event: Event::ConversationAgentSwitched(switched),
    };

    append(conn, meta, &now(conn)?, event).map(|_| ())?;

    Ok(session)
}

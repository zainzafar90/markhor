use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::Rewound;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::rewind::apply::apply_rewound;
use crate::rewind::rows::find_rewind;
use crate::rewind::turns::{last_shown_ordinal, refuse_if_running};
use crate::rewind::undo::apply_undone;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

#[derive(Clone, Serialize, Deserialize)]
pub struct Settlement {
    pub expected: u64,
    pub rewound: Rewound,
}

pub fn commit_rewind(
    conn: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
    settlement: &Settlement,
) -> Result<(), OpError> {
    if find_rewind(conn, settlement.rewound.rewind_id)?.is_some() {
        return Ok(());
    }

    refuse_if_leaving(conn, chat)?;
    refuse_if_running(conn, chat)?;

    if last_shown_ordinal(conn, chat)? != settlement.expected {
        return Err(OpError::rejected(
            ErrorCode::RewindStale,
            "This chat changed. Select a message to rewind again.",
        ));
    }

    let at = now(conn)?;

    apply_rewound(conn, chat, &settlement.rewound, &at)?;
    append(
        conn,
        meta,
        &at,
        NewEvent {
            conversation_id: chat,
            run_id: None,
            command_id: None,
            event: Event::ConversationRewound(settlement.rewound.clone()),
        },
    )?;

    Ok(())
}

pub fn settle_rewind(
    conn: &Connection,
    meta: EnvironmentMeta,
    restore_id: &str,
    state: &str,
) -> Result<(), OpError> {
    let (chat, payload): (String, Option<String>) = conn.query_row(
        "SELECT conversation_id, rewind FROM checkpoint_restores WHERE restore_id = ?1",
        [restore_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let Some(payload) = payload else {
        return Ok(());
    };
    let settlement: Settlement = serde_json::from_str(&payload)?;
    let chat = ConversationId(crate::command::receipt::parse_uuid(&chat)?);

    match state {
        "done" => commit_rewind(conn, meta, chat, &settlement),
        "undone" => {
            let id = settlement.rewound.rewind_id;
            let row =
                find_rewind(conn, id)?.ok_or_else(|| OpError::not_found("rewind is missing"))?;

            if row.state == "undone" {
                return Ok(());
            }

            apply_undone(conn, &row)?;
            append(
                conn,
                meta,
                &now(conn)?,
                NewEvent {
                    conversation_id: chat,
                    run_id: None,
                    command_id: None,
                    event: Event::ConversationRewindUndone { rewind_id: id },
                },
            )?;

            Ok(())
        }
        _ => Ok(()),
    }
}

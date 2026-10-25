use rusqlite::Connection;
use uuid::Uuid;
use zenro_contract::event::Event;
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::rewind::{RewindReply, RewindRequest, Rewound};
use zenro_contract::session_cut::StoredCut;

use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::rewind::cut::{read_cut, write_cut};
use crate::rewind::files::{put_files_back, restore_files};
use crate::rewind::hide::hide_from;
use crate::rewind::plan::{CutPlan, Facts, plan_cut, read_facts, stale};
use crate::rewind::reply::{earlier_rewind, reply_for};
use crate::rewind::rows::insert_rewind;
use crate::rewind::service::Rewinds;
use crate::rewind::turns::{last_shown_ordinal, refuse_if_running};
use crate::search::read::ensure_conversation;
use crate::store::open::EnvironmentMeta;

/* the one write; live commands and rebuild both end here */
pub fn apply_rewound(
    conn: &Connection,
    chat: ConversationId,
    rewound: &Rewound,
    at: &str,
) -> Result<(), OpError> {
    let prior = read_cut(conn, chat)?;

    insert_rewind(conn, chat, rewound, prior.as_ref(), at)?;
    hide_from(
        conn,
        chat,
        &rewound.rewind_id.to_string(),
        rewound.from_ordinal,
    )?;
    write_cut(conn, chat, rewound.cut.as_ref())
}

pub async fn rewind(
    rewinds: &Rewinds,
    chat: ConversationId,
    request: RewindRequest,
) -> Result<RewindReply, OpError> {
    let meta = rewinds.store.meta();
    let id = request.command_id.0;

    if let Some(done) = earlier_rewind(rewinds, chat, id).await? {
        return Ok(done);
    }

    let _hold = rewinds.hold(chat)?;
    let block = request.block_id.clone();
    let facts = rewinds
        .store
        .read(move |conn| {
            ensure_conversation(conn, chat)?;
            refuse_if_running(conn, chat)?;

            read_facts(conn, chat, &block)
        })
        .await?;

    stale(&facts, request.expected)?;

    let cut = match plan_cut(rewinds, &facts).await {
        CutPlan::Ready(cut) => cut,
        CutPlan::Unavailable(reason) => {
            return Err(OpError::rejected(ErrorCode::Unsupported, reason));
        }
    };

    rewinds.warm.release(chat, None).await;

    let restored = restore_files(rewinds, chat, &facts, id, request.files).await?;
    let decided = Decided {
        id,
        cut,
        restore_id: restored.map(|_| id),
        files_restored: restored.unwrap_or(0),
    };
    let committed = rewinds
        .store
        .write(move |tx| commit(tx, meta, chat, &facts, decided))
        .await;

    match committed {
        Ok(reply) => Ok(reply),
        Err(error) => {
            put_files_back(rewinds, chat, restored, id).await;

            Err(error)
        }
    }
}

/* what was settled outside the transaction */
struct Decided {
    id: Uuid,
    cut: StoredCut,
    restore_id: Option<Uuid>,
    files_restored: u64,
}

fn commit(
    tx: &rusqlite::Transaction<'_>,
    meta: EnvironmentMeta,
    chat: ConversationId,
    facts: &Facts,
    decided: Decided,
) -> Result<RewindReply, OpError> {
    refuse_if_running(tx, chat)?;

    if last_shown_ordinal(tx, chat)? != facts.last_shown {
        return Err(OpError::rejected(
            ErrorCode::RewindStale,
            "This chat changed. Select a message to rewind again.",
        ));
    }

    let at = now(tx)?;
    let rewound = Rewound {
        rewind_id: decided.id,
        drops_run: facts.turn.run_id,
        from_ordinal: facts.turn.ordinal,
        turns: facts.turns,
        restore_id: decided.restore_id,
        files_restored: decided.files_restored,
        cut: Some(decided.cut),
    };

    apply_rewound(tx, chat, &rewound, &at)?;
    append(
        tx,
        meta,
        &at,
        NewEvent {
            conversation_id: chat,
            run_id: None,
            command_id: None,
            event: Event::ConversationRewound(rewound),
        },
    )?;

    reply_for(tx, meta, decided.id, false)
}

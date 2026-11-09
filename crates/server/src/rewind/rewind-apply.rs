use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::{RewindReply, RewindRequest, Rewound};
use rusqlite::Connection;

use crate::checkpoint::restore_purpose::RestorePurpose;
use crate::handoff::rewind_apply::on_rewound;
use crate::handoff::rewind_floor::divider_floor;
use crate::op_error::OpError;
use crate::rewind::cut::{read_cut, write_cut};
use crate::rewind::hide::hide_from;
use crate::rewind::plan::{read_facts, stale};
use crate::rewind::plan_cut::{CutPlan, plan_cut};
use crate::rewind::reply::{earlier_rewind, reply_for};
use crate::rewind::rows::insert_rewind;
use crate::rewind::service::Rewinds;
use crate::rewind::settlement::{Settlement, commit_rewind};
use crate::rewind::turns::refuse_if_running;
use crate::search::read::ensure_conversation;
use crate::transfer::moves::refuse_if_leaving;

/* one write shared by live commands and rebuild */
pub fn apply_rewound(
    conn: &Connection,
    chat: ConversationId,
    rewound: &Rewound,
    at: &str,
) -> Result<(), OpError> {
    let prior = read_cut(conn, chat)?;

    /* the divider folds with its turn */
    let floor = divider_floor(conn, chat, rewound.drops_run, rewound.from_ordinal)?;

    insert_rewind(conn, chat, rewound, prior.as_ref(), at)?;
    hide_from(conn, chat, &rewound.rewind_id.to_string(), floor)?;
    write_cut(conn, chat, rewound.cut.as_ref())?;

    on_rewound(conn, chat, rewound, floor)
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

    let _hold = rewinds.hold(chat).await?;
    let block = request.block_id.clone();
    let facts = rewinds
        .store
        .read(move |conn| {
            ensure_conversation(conn, chat)?;
            refuse_if_leaving(conn, chat)?;
            refuse_if_running(conn, chat)?;

            read_facts(conn, chat, &block)
        })
        .await?;

    stale(&facts, request.expected)?;

    rewinds
        .barriers
        .reach(markhor_adapter_fake::Point::AfterSessionRead)
        .await;

    let cut = match plan_cut(rewinds, &facts).await {
        CutPlan::Ready(cut) => Some(cut),
        CutPlan::Untouched => None,
        CutPlan::Unavailable(reason) => {
            return Err(OpError::rejected(ErrorCode::Unsupported, reason));
        }
    };

    rewinds.warm.release(chat, None).await;

    let files = request.files.filter(|files| !files.is_empty());
    let rewound = Rewound {
        rewind_id: id,
        drops_run: facts.turn.run_id,
        from_ordinal: facts.floor,
        turns: facts.turns,
        restore_id: files.as_ref().map(|_| id),
        files_restored: files.as_ref().map_or(0, |files| files.len() as u64),
        cut,
        agent: facts.switch_back(),
    };
    let settlement = Settlement {
        expected: facts.last_shown,
        rewound,
    };

    if let Some(files) = files {
        rewinds
            .checkpoints
            .restore_request(
                chat,
                RestorePurpose::Rewind(settlement),
                files,
                &rewinds.barriers,
            )
            .await?;

        return rewinds
            .store
            .read(move |conn| reply_for(conn, meta, id, false))
            .await;
    }

    rewinds
        .store
        .write(move |tx| {
            commit_rewind(tx, meta, chat, &settlement)?;

            reply_for(tx, meta, id, false)
        })
        .await
}

/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts (boundaryAfter) */
use std::time::Duration;

use markhor_contract::adapter::{CutError, CutPoint, CutQuery};
use markhor_contract::ids::RunId;

use crate::fork_boundary::{boundary_after_turn, later_ids, open_session, position};
use crate::prompt_id::prompt_message_id;
use crate::server::Starting;

/* the cut is exclusive of the dropped message */
pub fn dropped_boundary(query: &CutQuery) -> String {
    query
        .dropped_ref
        .clone()
        .unwrap_or_else(|| prompt_message_id(query.drops_run))
}

/* the kept turn's end, so an unsent next run never blocks */
pub async fn cut_after_kept(
    server: Starting,
    query: &CutQuery,
    kept: RunId,
    limit: Duration,
) -> Result<CutPoint, CutError> {
    let api = open_session(server, &query.cwd, &query.native_session_id.0, limit).await?;
    let prompt = query
        .kept_ref
        .clone()
        .unwrap_or_else(|| prompt_message_id(kept));
    let messages = api
        .history_back_to(&prompt)
        .await
        .map_err(CutError::Unreadable)?;

    if position(&messages, &prompt).is_none() {
        return Ok(Some(dropped_boundary(query)));
    }

    let later = later_ids(&query.later_runs, &query.later_refs);

    boundary_after_turn(&messages, &prompt, &later).map_err(CutError::NotFound)
}

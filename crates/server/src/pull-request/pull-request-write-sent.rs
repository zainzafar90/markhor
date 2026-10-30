use markhor_contract::pull_request_draft::PrDraftKind;
use markhor_contract::pull_request_write::PrWrite;
use rusqlite::params;

use crate::op_error::OpError;
use crate::pull_request::write_drafts_check::{kind_text, thread_key};
use crate::store::handle::Store;

fn draft_key(write: &PrWrite) -> Option<(PrDraftKind, Option<&str>)> {
    match write {
        PrWrite::Comment { .. } => Some((PrDraftKind::Comment, None)),
        PrWrite::Reply { thread_id, .. } => Some((PrDraftKind::Reply, Some(thread_id.as_str()))),
        PrWrite::Review { .. } => Some((PrDraftKind::Review, None)),
        _ => None,
    }
}

/* only the revision the send named; a later save, even of the same words, stays */
pub async fn discard_sent_draft(
    store: &Store,
    repo: &str,
    number: u64,
    write: &PrWrite,
    revision: Option<u64>,
) -> Result<(), OpError> {
    let (Some((kind, thread)), Some(revision)) = (draft_key(write), revision) else {
        return Ok(());
    };
    let thread = thread_key(kind, thread)?;
    let number = i64::try_from(number)
        .map_err(|_| OpError::invalid("the pull request number is too large"))?;
    let repo = repo.to_owned();

    store
        .write(move |tx| {
            tx.execute(
                "DELETE FROM pr_drafts WHERE repo = ?1 AND number = ?2 AND kind = ?3
                 AND thread_id = ?4 AND revision = ?5",
                params![repo, number, kind_text(kind), thread, revision],
            )?;

            Ok(())
        })
        .await
}

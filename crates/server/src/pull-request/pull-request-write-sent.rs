use rusqlite::{OptionalExtension, params};
use zenro_contract::pull_request_draft::{PrDraftBody, PrDraftKind};
use zenro_contract::pull_request_write::{PrVerdict, PrWrite};

use crate::op_error::OpError;
use crate::pull_request::write_drafts::delete_draft;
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

/* the same words the client sends: trimmed text, an empty summary as none */
pub fn draft_was_sent(draft: &PrDraftBody, write: &PrWrite) -> bool {
    let text = draft.text.trim();

    match write {
        PrWrite::Comment { body } | PrWrite::Reply { body, .. } => text == body.trim(),
        PrWrite::Review {
            verdict,
            summary,
            comments,
        } => {
            let said = summary.as_deref().map(str::trim).unwrap_or_default();

            draft.verdict.unwrap_or(PrVerdict::Comment) == *verdict
                && text == said
                && draft.line_comments == *comments
        }
        _ => false,
    }
}

/* only the revision that went out; a newer one saved meanwhile stays */
pub async fn discard_sent_draft(
    store: &Store,
    repo: &str,
    number: u64,
    write: &PrWrite,
) -> Result<(), OpError> {
    let Some((kind, thread)) = draft_key(write) else {
        return Ok(());
    };
    let thread = thread_key(kind, thread)?;
    let number = i64::try_from(number)
        .map_err(|_| OpError::invalid("the pull request number is too large"))?;
    let (repo, write) = (repo.to_owned(), write.clone());

    store
        .write(move |tx| {
            let stored: Option<String> = tx
                .query_row(
                    "SELECT body FROM pr_drafts
                     WHERE repo = ?1 AND number = ?2 AND kind = ?3 AND thread_id = ?4",
                    params![repo, number, kind_text(kind), thread],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(stored) = stored else {
                return Ok(());
            };
            let draft: PrDraftBody = serde_json::from_str(&stored)?;

            if !draft_was_sent(&draft, &write) {
                return Ok(());
            }

            delete_draft(tx, &repo, number, kind, &thread)
        })
        .await
}

#[cfg(test)]
#[path = "pull-request-write-sent-tests.rs"]
mod tests;

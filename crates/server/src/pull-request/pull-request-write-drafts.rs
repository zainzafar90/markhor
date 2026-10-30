use markhor_contract::pull_request_draft::{PrDraft, PrDraftBody, PrDraftKind};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::pull_request::write_drafts_check::{BODY_CAP, check_draft, kind_text, thread_key};
use crate::store::handle::Store;

pub const DRAFTS_PER_PR: i64 = 100;

fn number_of(number: u64) -> Result<i64, OpError> {
    i64::try_from(number).map_err(|_| OpError::invalid("the pull request number is too large"))
}

fn rows(conn: &Connection, repo: &str, number: i64) -> Result<Vec<PrDraft>, OpError> {
    let mut statement = conn.prepare(
        "SELECT updated_at, revision, body FROM pr_drafts WHERE repo = ?1 AND number = ?2
         ORDER BY updated_at, kind, thread_id",
    )?;
    let found = statement.query_map(params![repo, number], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, u64>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut drafts = Vec::new();

    for each in found {
        let (updated_at, revision, body) = each?;

        drafts.push(PrDraft {
            updated_at,
            revision,
            draft: serde_json::from_str(&body)?,
        });
    }

    Ok(drafts)
}

pub async fn list_drafts(store: &Store, repo: &str, number: u64) -> Result<Vec<PrDraft>, OpError> {
    let (repo, number) = (repo.to_owned(), number_of(number)?);

    store.read(move |conn| rows(conn, &repo, number)).await
}

/* one row per kind and thread; saving again replaces it */
pub async fn put_draft(
    store: &Store,
    repo: &str,
    number: u64,
    body: PrDraftBody,
) -> Result<(), OpError> {
    check_draft(&body)?;

    let text = serde_json::to_string(&body)?;

    if text.len() > BODY_CAP {
        return Err(OpError::invalid("the draft is too large to keep"));
    }

    let thread = thread_key(body.kind, body.thread_id.as_deref())?;
    let (repo, number) = (repo.to_owned(), number_of(number)?);

    store
        .write(move |tx| {
            let kind = kind_text(body.kind);
            let exists = tx
                .query_row(
                    "SELECT 1 FROM pr_drafts
                     WHERE repo = ?1 AND number = ?2 AND kind = ?3 AND thread_id = ?4",
                    params![repo, number, kind, thread],
                    |_| Ok(()),
                )
                .optional()?
                .is_some();
            let held: i64 = tx.query_row(
                "SELECT COUNT(*) FROM pr_drafts WHERE repo = ?1 AND number = ?2",
                params![repo, number],
                |row| row.get(0),
            )?;

            if !exists && held >= DRAFTS_PER_PR {
                return Err(OpError::invalid(format!(
                    "a pull request keeps at most {DRAFTS_PER_PR} drafts"
                )));
            }

            /* one clock for all drafts: a deleted row's revision is never handed out again */
            tx.execute("UPDATE pr_draft_clock SET value = value + 1", [])?;

            let revision: i64 =
                tx.query_row("SELECT value FROM pr_draft_clock", [], |row| row.get(0))?;

            tx.execute(
                "INSERT INTO pr_drafts (repo, number, kind, thread_id, updated_at, body, revision)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (repo, number, kind, thread_id)
                 DO UPDATE SET updated_at = excluded.updated_at, body = excluded.body,
                     revision = excluded.revision",
                params![repo, number, kind, thread, now(tx)?, text, revision],
            )?;

            Ok(())
        })
        .await
}

pub async fn discard_draft(
    store: &Store,
    repo: &str,
    number: u64,
    kind: PrDraftKind,
    thread_id: Option<&str>,
) -> Result<(), OpError> {
    let thread = thread_key(kind, thread_id)?;
    let (repo, number) = (repo.to_owned(), number_of(number)?);

    store
        .write(move |tx| delete_draft(tx, &repo, number, kind, &thread))
        .await
}

pub fn delete_draft(
    conn: &Connection,
    repo: &str,
    number: i64,
    kind: PrDraftKind,
    thread: &str,
) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM pr_drafts WHERE repo = ?1 AND number = ?2 AND kind = ?3 AND thread_id = ?4",
        params![repo, number, kind_text(kind), thread],
    )?;

    Ok(())
}

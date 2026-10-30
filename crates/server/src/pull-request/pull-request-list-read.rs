use std::sync::Arc;
use std::time::Duration;

use markhor_contract::pull_request_facts::PrFailure;
use tokio::join;

use crate::pull_request::json::unreadable;
use crate::pull_request::list::{fetch_limit, page_of, read_login, read_rows, repo_of_rows};
use crate::pull_request::repo::Scope;
use crate::pull_request::state::{HeldRows, IDENTITY_TTL, LIST_TTL, ListRead, PrCaches};

pub async fn read_list(
    scope: Scope<'_>,
    caches: &PrCaches,
    cursor: usize,
    force: bool,
) -> Result<ListRead, PrFailure> {
    let (login, held) = join!(
        login(scope, caches, force),
        held_rows(scope, caches, cursor, force)
    );
    let (login, held) = (login?, held?);
    let (rows, next_cursor) = page_of(&held.rows, cursor, &login)?;

    /* never show another repo's rows */
    if repo_of_rows(&held.rows).is_some_and(|repo| !repo.eq_ignore_ascii_case(scope.repo)) {
        return Err(unreadable("pr list", "answered for another repository"));
    }

    Ok(ListRead {
        repo: scope.repo.to_owned(),
        rows,
        next_cursor,
    })
}

async fn held_rows(
    scope: Scope<'_>,
    caches: &PrCaches,
    cursor: usize,
    force: bool,
) -> Result<Arc<HeldRows>, PrFailure> {
    let ttl = |held: &HeldRows| {
        if held.covers(cursor) {
            LIST_TTL
        } else {
            Duration::ZERO
        }
    };

    caches
        .list
        .get(scope.key(0), force, ttl, || {
            caches.load(scope, force, || load_rows(scope, cursor))
        })
        .await
}

async fn load_rows(scope: Scope<'_>, cursor: usize) -> Result<HeldRows, PrFailure> {
    let limit = fetch_limit(cursor);
    let rows = read_rows(scope, limit).await?;

    Ok(HeldRows {
        complete: rows.len() < limit,
        rows,
    })
}

async fn login(scope: Scope<'_>, caches: &PrCaches, force: bool) -> Result<Arc<String>, PrFailure> {
    let key = scope.dir.display().to_string();

    caches
        .identity
        .get(
            key,
            false,
            |_| IDENTITY_TTL,
            || caches.load(scope, force, || read_login(scope.dir)),
        )
        .await
}

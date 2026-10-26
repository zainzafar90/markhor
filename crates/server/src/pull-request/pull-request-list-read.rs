use std::path::Path;
use std::sync::Arc;

use tokio::join;
use zenro_contract::pull_request_facts::PrFailure;

use crate::pull_request::json::unreadable;
use crate::pull_request::list::{fetch_limit, page_of, read_login, read_rows, repo_of_rows};
use crate::pull_request::repo::Scope;
use crate::pull_request::state::{IDENTITY_TTL, LIST_TTL, ListRead, PrCaches};

pub async fn read_list(
    scope: Scope<'_>,
    caches: &PrCaches,
    cursor: usize,
    force: bool,
) -> Result<Arc<ListRead>, PrFailure> {
    let key = format!("{}\n{cursor}", scope.key(0));

    caches
        .list
        .get(key, force, |_| LIST_TTL, || load(scope, caches, cursor))
        .await
}

async fn load(scope: Scope<'_>, caches: &PrCaches, cursor: usize) -> Result<ListRead, PrFailure> {
    let (login, listed) = join!(
        login(scope.dir, caches),
        read_rows(scope, fetch_limit(cursor))
    );
    let (login, listed) = (login?, listed?);
    let (rows, next_cursor) = page_of(&listed, cursor, &login)?;

    /* rows of another repo are never shown as this one's */
    if repo_of_rows(&listed).is_some_and(|repo| !repo.eq_ignore_ascii_case(scope.repo)) {
        return Err(unreadable("pr list", "answered for another repository"));
    }

    Ok(ListRead {
        repo: scope.repo.to_owned(),
        rows,
        next_cursor,
    })
}

async fn login(dir: &Path, caches: &PrCaches) -> Result<Arc<String>, PrFailure> {
    let key = dir.display().to_string();

    caches
        .identity
        .get(key, false, |_| IDENTITY_TTL, || read_login(dir))
        .await
}

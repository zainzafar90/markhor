use std::path::Path;
use std::sync::Arc;

use tokio::join;
use zenro_contract::pull_request_facts::PrFailure;

use crate::pull_request::json::unreadable;
use crate::pull_request::list::{
    fetch_limit, page_of, read_login, read_repo, read_rows, repo_of_rows,
};
use crate::pull_request::state::{IDENTITY_TTL, LIST_TTL, ListRead, PrCaches};

pub async fn read_list(
    dir: &Path,
    caches: &PrCaches,
    cursor: usize,
    force: bool,
) -> Result<Arc<ListRead>, PrFailure> {
    let key = format!("{}\n{cursor}", dir.display());

    caches
        .list
        .get(key, force, |_| LIST_TTL, || load(dir, caches, cursor))
        .await
}

async fn load(dir: &Path, caches: &PrCaches, cursor: usize) -> Result<ListRead, PrFailure> {
    let (login, listed) = join!(login(dir, caches), read_rows(dir, fetch_limit(cursor)));
    let (login, listed) = (login?, listed?);
    let (rows, next_cursor) = page_of(&listed, cursor, &login)?;
    let repo = match repo_of_rows(&listed) {
        Some(repo) => repo,
        None => read_repo(dir).await?,
    };

    if repo.is_empty() {
        return Err(unreadable("pr list", "no repository name"));
    }

    Ok(ListRead {
        repo,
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

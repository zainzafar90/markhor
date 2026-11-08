/* ported from T3 Code (MIT): packages/source-control-github/src/server/pullRequestMutations.graphql.ts */
use markhor_contract::git_action::MergeMethod;

use crate::git::merge_method::{choose, flag, last_used, read_repo};
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::repo::Scope;
use crate::pull_request::write_run::gh_write;
use crate::pull_request::write_stop::WriteStop;
use crate::store::handle::Store;

/* host merges later; head pinned */
pub async fn auto_merge(
    scope: Scope<'_>,
    store: &Store,
    number: u64,
    head: &str,
    enabled: bool,
    method: Option<MergeMethod>,
) -> Result<(), WriteStop> {
    let number = number.to_string();

    if !enabled {
        let args = [
            "pr",
            "merge",
            &number,
            "--disable-auto",
            "--repo",
            scope.repo,
        ];

        return Ok(gh_write(scope.dir, &args, None, GH_DEADLINE).await?);
    }

    let methods = read_repo(scope.dir, scope.repo).await?;
    let last = last_used(store, &methods.repo).await?;
    let chosen = choose(&methods.allowed, method, last)?;
    let args = [
        "pr",
        "merge",
        &number,
        "--auto",
        flag(chosen),
        "--match-head-commit",
        head,
        "--repo",
        scope.repo,
    ];

    Ok(gh_write(scope.dir, &args, None, GH_DEADLINE).await?)
}

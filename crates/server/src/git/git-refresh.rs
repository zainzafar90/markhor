use std::path::Path;

use zenro_contract::git_status::{FetchState, GitStatusReply, PrSummary, PrUnavailable};
use zenro_contract::ids::EnvironmentId;
use zenro_contract::reply::ErrorCode;

use crate::git::chat::Chat;
use crate::git::command::{FETCH_STEP, Tool, run};
use crate::git::failure::{Failure, classify};
use crate::git::pr_read::find_pr;
use crate::git::remote::{fetch_remote, push_remote, remote_url};
use crate::git::repo::current_branch;
use crate::git::status::{ReplyParts, status_reply};
use crate::op_error::OpError;

/* fetch and the PR lookup run together, then one local read */
pub async fn refresh_reply(
    environment_id: EnvironmentId,
    chat: &Chat,
) -> Result<GitStatusReply, OpError> {
    let dir = chat.folder();
    let branch = current_branch(&dir).await?;
    let remote = match &branch {
        Some(branch) => push_remote(&dir, branch).await?,
        None => None,
    };
    let fetch_remote = match &branch {
        Some(branch) => fetch_remote(&dir, branch).await?,
        None => None,
    };
    let (fetch, (pr, pr_unavailable)) = tokio::join!(
        fetch_state(&dir, fetch_remote.as_deref()),
        pr_state(&dir, remote.as_deref(), branch.as_deref())
    );
    let parts = ReplyParts {
        fetch,
        pr,
        pr_unavailable,
    };

    status_reply(environment_id, chat, parts).await
}

async fn fetch_state(dir: &Path, remote: Option<&str>) -> FetchState {
    let Some(remote) = remote else {
        return FetchState::NotRun;
    };
    let args = ["fetch", "--quiet", "--no-tags", remote];

    match run(Tool::Git, dir, &args, FETCH_STEP).await {
        Ok(output) if output.success => FetchState::Done,
        Ok(output) => match classify("fetch", &output.stderr, false) {
            Failure::Auth => FetchState::AuthFailed,
            _ => FetchState::Failed,
        },
        Err(error) => {
            tracing::info!(%error, "background fetch did not finish");

            FetchState::Failed
        }
    }
}

/* only GitHub remotes have a PR to ask about */
async fn pr_state(
    dir: &Path,
    remote: Option<&str>,
    branch: Option<&str>,
) -> (Option<PrSummary>, Option<PrUnavailable>) {
    let (Some(remote), Some(branch)) = (remote, branch) else {
        return (None, None);
    };
    let url = match remote_url(dir, remote).await {
        Ok(url) => url,
        Err(error) => {
            tracing::info!(%error, "could not resolve the PR remote");

            return (None, Some(PrUnavailable::Unreachable));
        }
    };

    if !url.is_some_and(|url| url.contains("github.com")) {
        return (None, None);
    }

    match find_pr(dir, branch).await {
        Ok(pr) => (pr, None),
        Err(OpError::Rejected {
            code: ErrorCode::GhMissing,
            ..
        }) => (None, Some(PrUnavailable::GhMissing)),
        Err(OpError::Rejected {
            code: ErrorCode::GhLoggedOut,
            ..
        }) => (None, Some(PrUnavailable::GhLoggedOut)),
        Err(error) => {
            tracing::info!(%error, "could not read the PR");

            (None, Some(PrUnavailable::Unreachable))
        }
    }
}

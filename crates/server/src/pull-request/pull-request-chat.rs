/* ported from T3 Code (MIT): apps/server/src/git/GitManager.ts preparePullRequestThread */
use std::path::Path;

use markhor_contract::ids::{ProjectId, WorktreeId};
use markhor_contract::pull_request_chat::OpenPrChat;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::conversation::create::{CreateContext, create_conversation};
use crate::git::command::{FETCH_STEP, Tool, run};
use crate::git::repo::commit_of;
use crate::op_error::OpError;
use crate::pull_request::read::Reader;
use crate::pull_request::repo::{Scope, remote_name};
use crate::pull_request::write_stop::{WriteStop, require_head};
use crate::server_app::App;
use crate::store::handle::Store;
use crate::worktree::row::store_pr;

const TITLE_CAP: usize = 100;

fn tracking_ref(number: u64) -> String {
    format!("refs/markhor/pr/{number}")
}

/* -- keeps remote names from being flags */
async fn fetch_head(dir: &Path, number: u64) -> Result<String, OpError> {
    let remote = remote_name(dir).await?;
    let tracking = tracking_ref(number);
    let refspec = format!("+refs/pull/{number}/head:{tracking}");
    let args = ["fetch", "--no-tags", "--quiet", "--", &remote, &refspec];
    let fetched = run(Tool::Git, dir, &args, FETCH_STEP).await?;

    if !fetched.success {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "could not fetch the pull request head from the remote",
        ));
    }

    Ok(commit_of(dir, &tracking).await?)
}

fn title_of(header: &PrHeader) -> String {
    let title = format!("PR #{} {}", header.number, header.title);

    title.chars().take(TITLE_CAP).collect()
}

fn request_of(
    body: OpenPrChat,
    project_id: ProjectId,
    header: &PrHeader,
    commit: String,
) -> CreateConversation {
    CreateConversation {
        conversation_id: body.conversation_id,
        title: Some(title_of(header)),
        cwd: None,
        harness: None,
        acp_agent: None,
        project_id: Some(project_id),
        mode: Some(ConversationMode::Worktree),
        subagents: None,
        base: Some(commit),
        branch: Some(format!("pr-{}", header.number)),
        reuse_worktree: None,
    }
}

async fn link_pr(
    store: &Store,
    worktree: Option<WorktreeId>,
    header: &PrHeader,
) -> Result<(), OpError> {
    let Some(id) = worktree else {
        return Err(OpError::Persistence("the new chat has no worktree".into()));
    };
    let url = header.url.clone();
    let number = header.number;

    store
        .write(move |tx| store_pr(tx, id, Some(&url), Some(number)))
        .await
}

/* fetched head must match the seen head */
pub async fn open_pr_chat(
    app: &App,
    scope: Scope<'_>,
    project_id: ProjectId,
    number: u64,
    body: OpenPrChat,
) -> Result<ConversationCreatedReply, WriteStop> {
    let reader = Reader {
        scope,
        caches: &app.pull_requests,
    };
    let header = reader.header(number, true).await?;

    require_head(&header.head_sha, &body.head)?;

    let commit = fetch_head(scope.dir, number).await?;

    require_head(&commit, &header.head_sha)?;

    let context = CreateContext {
        store: &app.store,
        data_dir: &app.data_dir,
        adapters: &app.submit.adapters,
        barriers: &app.barriers,
        scripts: &app.scripts,
        worktrees: &app.worktrees,
    };
    let reply =
        create_conversation(&context, request_of(body, project_id, &header, commit)).await?;

    link_pr(&app.store, reply.worktree_id, &header).await?;

    Ok(reply)
}

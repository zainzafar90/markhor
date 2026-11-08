/* ported from T3 Code (MIT): apps/server/src/git/GitManager.ts preparePullRequestThread */
use std::path::Path;

use markhor_contract::ids::{ProjectId, WorktreeId};
use markhor_contract::pull_request_chat::OpenPrChat;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::conversation::create::{CreateContext, create_conversation_held};
use crate::git::command::{FETCH_STEP, Tool, ToolError, run};
use crate::git::repo::commit_of;
use crate::op_error::OpError;
use crate::pull_request::chat_advance::advance_reused;
use crate::pull_request::chat_find::find_pr_worktree;
use crate::pull_request::chat_place::{Wanted, made_branch, place, track};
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

/* none before the first open */
async fn tracked_head(dir: &Path, number: u64) -> Result<Option<String>, OpError> {
    match commit_of(dir, &tracking_ref(number)).await {
        Ok(commit) => Ok(Some(commit)),
        Err(ToolError::Failed(_)) => Ok(None),
        Err(other) => Err(other.into()),
    }
}

/* -- keeps remote names from being flags */
async fn fetch_head(dir: &Path, remote: &str, number: u64) -> Result<String, OpError> {
    let tracking = tracking_ref(number);
    let refspec = format!("+refs/pull/{number}/head:{tracking}");
    let args = ["fetch", "--no-tags", "--quiet", "--", remote, &refspec];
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

struct Target {
    base: Option<String>,
    branch: Option<String>,
    reuse: Option<WorktreeId>,
}

fn request_of(
    body: OpenPrChat,
    project_id: ProjectId,
    header: &PrHeader,
    target: Target,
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
        base: target.base,
        branch: target.branch,
        reuse_worktree: target.reuse,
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

    let remote = remote_name(scope.dir).await?;
    let before = tracked_head(scope.dir, number).await?;
    let commit = fetch_head(scope.dir, &remote, number).await?;

    require_head(&commit, &header.head_sha)?;

    let existing = find_pr_worktree(&app.store, project_id, number).await?;
    let mut held = None;
    let (target, branch) = match &existing {
        Some(worktree) => {
            held = advance_reused(app, worktree, &commit, before.as_deref()).await?;

            let target = Target {
                base: None,
                branch: None,
                reuse: Some(worktree.worktree_id),
            };

            (target, worktree.branch.clone())
        }
        None => {
            let wanted = Wanted {
                header: &header,
                commit: &commit,
                before: before.as_deref(),
            };
            let made =
                made_branch(app, scope.dir, project_id, body.conversation_id, &wanted).await?;
            let branch = match made {
                Some(branch) => branch,
                None => place(scope.dir, &remote, &header, &commit).await?.branch,
            };
            let target = Target {
                base: Some(commit),
                branch: Some(branch.clone()),
                reuse: None,
            };

            (target, branch)
        }
    };

    let context = CreateContext {
        store: &app.store,
        data_dir: &app.data_dir,
        adapters: &app.submit.adapters,
        barriers: &app.barriers,
        scripts: &app.scripts,
        worktrees: &app.worktrees,
    };
    let request = request_of(body, project_id, &header, target);
    let reply = create_conversation_held(&context, request, held).await?;

    link_pr(&app.store, reply.worktree_id, &header).await?;

    if branch == header.head_branch {
        track(Path::new(&reply.cwd), &branch, &remote, &header.head_branch).await?;
    }

    Ok(reply)
}

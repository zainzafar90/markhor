use std::path::Path;
use std::time::Duration;

use zenro_contract::checkpoint::{ChangeKind, FileChange};
use zenro_contract::git::{DIFF_FILE_CAP, DiffFileStatus};
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::turn_diff::{TurnDiffReply, TurnSummary, TurnUntil};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::snapshot::{CaptureFail, Taken, capture};
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::summary::summarize;
use crate::checkpoint::turn_list::{head_moved, list_turns};
use crate::checkpoint::turn_span::{Span, SpanEnd, load_span};
use crate::checkpoint::untracked::SKIP_PATHS_KEPT;
use crate::git::command::ToolError;
use crate::git::diff_join::{Counted, tracked_files};
use crate::git::diff_parse::{Changed, PatchBudget};
use crate::git::diff_stream::{Section, collect_patches};
use crate::op_error::OpError;

const TURN_DIFF_BUDGET: Duration = Duration::from_secs(15);

/* where the diff stops: a saved tree, or the folder now */
struct Stop {
    tree: String,
    head: Option<String>,
    stands_in: bool,
    skipped: Vec<String>,
    skipped_total: u64,
}

impl Checkpoints {
    /* stored rows only; no git runs */
    pub async fn turn_list(&self, chat: ConversationId) -> Result<Vec<TurnSummary>, OpError> {
        let running = self.running();

        self.inner
            .store
            .read(move |conn| list_turns(conn, chat, &running))
            .await
    }

    pub async fn turn_diff(
        &self,
        chat: ConversationId,
        from: RunId,
        until: TurnUntil,
    ) -> Result<TurnDiffReply, OpError> {
        let running = self.running();
        let span = self
            .inner
            .store
            .read(move |conn| load_span(conn, chat, from, until, &running))
            .await?;
        let store = ProjectStore::new(&self.inner.root, span.project);
        let deadline = Deadline::after(TURN_DIFF_BUDGET);
        let stop = self.stop_of(chat, &span, &store, deadline).await?;
        let env = GitEnv::bare(store.dir());
        let (summary, sections) = tokio::try_join!(
            summarize(&env, &span.from_tree, &stop.tree, deadline),
            tree_patches(&env, &span.from_tree, &stop.tree),
        )?;
        let additions = summary.changes.iter().map(|change| change.added).sum();
        let deletions = summary.changes.iter().map(|change| change.deleted).sum();
        let counted = summary.changes.iter().map(counted).collect();
        let files = tracked_files(counted, sections, &mut PatchBudget::default());

        Ok(TurnDiffReply {
            environment_id: self.inner.store.meta().environment_id,
            conversation_id: chat,
            from_run_id: from,
            until,
            stands_in: stop.stands_in,
            head_moved: head_moved(span.from_head, stop.head),
            files,
            total_files: summary.total,
            additions,
            deletions,
            truncated: summary.total > DIFF_FILE_CAP as u64,
            skipped: stop.skipped,
            skipped_total: stop.skipped_total,
        })
    }

    async fn stop_of(
        &self,
        chat: ConversationId,
        span: &Span,
        store: &ProjectStore,
        deadline: Deadline,
    ) -> Result<Stop, OpError> {
        match &span.end {
            SpanEnd::Tree {
                tree,
                head,
                stands_in,
            } => Ok(Stop {
                tree: tree.clone(),
                head: head.clone(),
                stands_in: *stands_in,
                skipped: span.skipped.clone(),
                skipped_total: span.skipped_total,
            }),
            SpanEnd::Now => {
                let taken = self.read_now(chat, &span.cwd, store, deadline).await?;

                Ok(now_stop(span, taken))
            }
        }
    }

    /* the folder read-only: a tree in the private store, nothing written to the checkout */
    async fn read_now(
        &self,
        chat: ConversationId,
        cwd: &str,
        store: &ProjectStore,
        deadline: Deadline,
    ) -> Result<Taken, OpError> {
        if !Path::new(cwd).is_dir() {
            return Err(OpError::rejected(
                ErrorCode::PathNotFound,
                "this chat's folder is gone",
            ));
        }

        let lock = self.chat_lock(chat);
        let _held = lock.lock().await;

        capture(store, chat, Path::new(cwd), deadline)
            .await
            .map_err(capture_error)
    }
}

fn now_stop(span: &Span, taken: Taken) -> Stop {
    let mut skipped = span.skipped.clone();

    skipped.extend(taken.skipped.into_iter().map(|skip| skip.path));
    skipped.sort();
    skipped.dedup();
    skipped.truncate(SKIP_PATHS_KEPT);

    Stop {
        tree: taken.tree,
        head: taken.head,
        stands_in: false,
        skipped,
        skipped_total: span.skipped_total.max(taken.skipped_total),
    }
}

async fn tree_patches(env: &GitEnv, from: &str, to: &str) -> Result<Vec<Section>, ToolError> {
    let args = ["diff", "-M", "--no-color", "--no-ext-diff", from, to, "--"];

    collect_patches(env.spawn(&args, false)?, DIFF_FILE_CAP).await
}

fn counted(change: &FileChange) -> Counted {
    let status = match change.kind {
        ChangeKind::Added => DiffFileStatus::Added,
        ChangeKind::Modified => DiffFileStatus::Modified,
        ChangeKind::Deleted => DiffFileStatus::Deleted,
        ChangeKind::Renamed => DiffFileStatus::Renamed,
    };
    let lines = |count: u64| u32::try_from(count).unwrap_or(u32::MAX);
    let changed = Changed {
        status,
        path: change.path.clone(),
        old_path: change.from.clone(),
    };

    (changed, Some((lines(change.added), lines(change.deleted))))
}

fn capture_error(fail: CaptureFail) -> OpError {
    match fail {
        CaptureFail::NotGit => OpError::rejected(
            ErrorCode::NotAGitRepo,
            "this chat's folder is not a git repository",
        ),
        CaptureFail::TimedOut => OpError::rejected(
            ErrorCode::GitTimeout,
            "reading the folder took too long; outcome unknown",
        ),
        CaptureFail::Failed(error) => {
            tracing::error!(%error, "turn diff could not read the folder");

            OpError::rejected(ErrorCode::GitFailed, "the folder could not be read")
        }
    }
}

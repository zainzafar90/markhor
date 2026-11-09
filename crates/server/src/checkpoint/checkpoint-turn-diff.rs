use std::path::Path;
use std::time::Duration;

use markhor_contract::git::DIFF_FILE_CAP;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::turn_diff::{TurnDiffReply, TurnSummary, TurnUntil};

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::scratch::{Scratch, keep_if_within_budget};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::snapshot::{CaptureFail, Taken, capture_in};
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::summary::summarize;
use crate::checkpoint::turn_files::turn_files;
use crate::checkpoint::turn_list::{head_moved, list_turns};
use crate::checkpoint::turn_span::{Span, SpanEnd, load_span};
use crate::checkpoint::untracked::SKIP_PATHS_KEPT;
use crate::op_error::OpError;

const TURN_DIFF_BUDGET: Duration = Duration::from_secs(15);

/* stops at a saved tree or current folder */
struct Stop {
    tree: String,
    head: Option<String>,
    stands_in: bool,
    skipped: Vec<String>,
    skipped_total: u64,
    /* now tree lives here, not durable store */
    live: Option<Scratch>,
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
        let _store = self.read_store(&store).await;
        let deadline = Deadline::after(TURN_DIFF_BUDGET);
        let mut stop = self.stop_of(chat, &span, &store, deadline).await?;
        let live = stop.live.take();

        let env = live.as_ref().map_or_else(
            || GitEnv::bare(store.dir()),
            |live| GitEnv::bare(store.dir()).with_objects(live.objects()),
        );

        let summary = summarize(&env, &span.from_tree, &stop.tree, deadline).await?;
        let files = turn_files(&env, &span.from_tree, &stop.tree, &summary, deadline).await?;
        let additions = summary.changes.iter().map(|change| change.added).sum();
        let deletions = summary.changes.iter().map(|change| change.deleted).sum();

        /* keep only after list completes; patches read it */
        if let Some(live) = live
            && !keep_if_within_budget(live, &store).await
        {
            return Err(checkpoint_unavailable(
                "these changes are too large to show now",
            ));
        }

        Ok(TurnDiffReply {
            environment_id: self.inner.store.meta().environment_id,
            conversation_id: chat,
            from_run_id: from,
            until,
            stands_in: stop.stands_in,
            head_moved: head_moved(span.from_head, stop.head),
            tree: stop.tree,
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
                live: None,
            }),
            SpanEnd::Now => {
                let (taken, scratch) = self.read_now(chat, &span.cwd, store, deadline).await?;

                Ok(now_stop(span, taken, scratch))
            }
        }
    }

    /* read-only: tree goes to scratch, checkout untouched */
    async fn read_now(
        &self,
        chat: ConversationId,
        cwd: &str,
        store: &ProjectStore,
        deadline: Deadline,
    ) -> Result<(Taken, Scratch), OpError> {
        if !Path::new(cwd).is_dir() {
            return Err(OpError::rejected(
                ErrorCode::PathNotFound,
                "this chat's folder is gone",
            ));
        }

        let lock = self.chat_lock(chat);
        let _held = lock.lock().await;

        let made = {
            let store = store.clone();

            tokio::task::spawn_blocking(move || Scratch::create(&store, chat)).await
        };

        let scratch = made
            .map_err(|error| OpError::Persistence(format!("scratch setup failed: {error}")))?
            .map_err(|error| OpError::Persistence(format!("scratch setup failed: {error}")))?;

        let taken = capture_in(store, chat, Path::new(cwd), deadline, Some(&scratch))
            .await
            .map_err(capture_error)?;

        Ok((taken, scratch))
    }
}

fn now_stop(span: &Span, taken: Taken, scratch: Scratch) -> Stop {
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
        live: Some(scratch),
    }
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

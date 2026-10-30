use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_contract::checkpoint::CheckpointKind;
use markhor_contract::ids::ConversationId;

use crate::checkpoint::facts::build;
use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::rows::{Subject, unfinished_start};
use crate::checkpoint::service::{Checkpoints, Live};
use crate::checkpoint::snapshot::{CaptureFail, Taken, capture};
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::summary::{Summary, summarize};
use crate::run::record::RunScope;

/* a capture keeps going this long after the turn stopped waiting */
const BACKGROUND_BUDGET: Duration = Duration::from_secs(30);

pub struct Job {
    store: ProjectStore,
    chat: ConversationId,
    cwd: PathBuf,
    /* the start tree an end is summarised against */
    base: Option<String>,
}

pub struct Done {
    pub taken: Taken,
    pub summary: Option<Summary>,
}

impl Job {
    pub fn new(
        store: ProjectStore,
        chat: ConversationId,
        cwd: &Path,
        base: Option<String>,
    ) -> Self {
        Self {
            store,
            chat,
            cwd: cwd.to_path_buf(),
            base,
        }
    }
}

impl Checkpoints {
    /* the capture is its own task, so a timeout never kills the index fill */
    pub(super) async fn attempt(&self, job: Job, wait: Duration) -> Result<Done, CaptureFail> {
        let lock = self.chat_lock(job.chat);
        let store_lock = self.store_lock(&job.store);
        let chat = job.chat;
        let task = tokio::spawn(async move {
            let _held = lock.lock_owned().await;
            let _store = store_lock.read_owned().await;

            run_job(job).await
        });
        let result = match tokio::time::timeout(wait, task).await {
            Err(_) => Err(CaptureFail::TimedOut),
            Ok(Err(joined)) => Err(CaptureFail::Failed(format!(
                "capture task failed: {joined}"
            ))),
            Ok(Ok(result)) => result,
        };

        if let Err(CaptureFail::Failed(error)) = &result {
            tracing::error!(conversation_id = %chat, %error, "checkpoint capture failed");
        }

        result
    }

    /* a crashed turn has no end; the next start stands in for it */
    pub(super) fn settle_unfinished(&self, scope: &RunScope, live: Live) {
        let Ok(tree) = live.start.clone() else {
            return;
        };
        let (this, scope) = (self.clone(), *scope);

        tokio::spawn(async move {
            let (chat, run) = (scope.conversation_id, scope.run_id);
            let found = this
                .inner
                .store
                .read(move |conn| unfinished_start(conn, chat, run))
                .await;

            let Ok(Some((previous, base))) = found else {
                return;
            };

            let started = Instant::now();
            let env = GitEnv::bare(live.store.dir());
            let summary = summarize(&env, &base, &tree, Deadline::after(BACKGROUND_BUDGET)).await;
            let Some(cwd) = live.cwd.to_str() else {
                tracing::error!("checkpoint folder is not utf-8");

                return;
            };
            let taken = Taken {
                cwd: cwd.to_owned(),
                tree,
                head: None,
                skipped: Vec::new(),
                skipped_total: 0,
            };
            /* an unread summary is an error, never empty */
            let (taken, summary) = match summary {
                Ok(summary) => (Ok(taken), Some(summary)),
                Err(error) => {
                    tracing::error!(conversation_id = %chat, %error, "stand-in summary failed");

                    (Err(CaptureFail::from(error)), None)
                }
            };
            let mut built = build(CheckpointKind::End, taken, summary);

            built.facts.standin = true;

            let subject = Subject {
                run_id: previous,
                command_id: None,
                ..Subject::from(&scope)
            };

            this.record(subject, built, started).await;
        });
    }
}

async fn run_job(job: Job) -> Result<Done, CaptureFail> {
    let deadline = Deadline::after(BACKGROUND_BUDGET);
    let taken = capture(&job.store, job.chat, &job.cwd, deadline).await?;
    let summary = match &job.base {
        Some(base) => {
            Some(summarize(&GitEnv::bare(job.store.dir()), base, &taken.tree, deadline).await?)
        }
        None => None,
    };

    Ok(Done { taken, summary })
}

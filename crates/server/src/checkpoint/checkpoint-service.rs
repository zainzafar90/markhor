use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::Mutex as AsyncMutex;
use tokio::sync::RwLock;
use zenro_contract::checkpoint::{CheckpointKind, CheckpointReason};
use zenro_contract::ids::{ConversationId, RunId};

use crate::checkpoint::attempt::Job;
use crate::checkpoint::facts::{Built, build};
use crate::checkpoint::rows::{NewCheckpoint, Subject, chat_project, insert_checkpoint};
use crate::checkpoint::snapshot::CaptureFail;
use crate::checkpoint::store::{ProjectStore, sweep_leftovers};
use crate::dispatch::folder_locks::{FolderGuard, FolderLocks};
use crate::run::record::RunScope;
use crate::store::handle::Store;

/* the turn waits this long; the capture itself may run on */
pub const START_WAIT: Duration = Duration::from_secs(2);
pub const END_WAIT: Duration = Duration::from_secs(30);

/* what the start of a live turn left behind */
#[derive(Clone)]
pub(super) struct Live {
    pub store: ProjectStore,
    pub cwd: PathBuf,
    pub start: Result<String, CheckpointReason>,
}

pub(super) struct Inner {
    pub store: Store,
    pub root: PathBuf,
    pub folders: Arc<FolderLocks>,
    pub repairs: Mutex<Vec<FolderGuard>>,
    pub stores: Mutex<HashMap<PathBuf, Arc<RwLock<()>>>>,
    chats: Mutex<HashMap<ConversationId, Arc<AsyncMutex<()>>>>,
    runs: Mutex<HashMap<RunId, Live>>,
}

#[derive(Clone)]
pub struct Checkpoints {
    pub(super) inner: Arc<Inner>,
}

impl Checkpoints {
    pub fn open(data_dir: &Path, store: Store, folders: Arc<FolderLocks>) -> std::io::Result<Self> {
        let root = data_dir.join("checkpoints");

        std::fs::create_dir_all(&root)?;
        sweep_leftovers(&root);

        Ok(Self {
            inner: Arc::new(Inner {
                store,
                root,
                folders,
                repairs: Mutex::default(),
                stores: Mutex::default(),
                chats: Mutex::default(),
                runs: Mutex::default(),
            }),
        })
    }

    /* never fails the turn: a failed capture is a row that says so */
    pub async fn capture_start(&self, scope: &RunScope, cwd: &str) {
        let chat = scope.conversation_id;
        let project = self
            .inner
            .store
            .read(move |conn| chat_project(conn, chat))
            .await;
        let project = match project {
            Ok(Some(project)) => project,
            Ok(None) => return,
            Err(error) => {
                tracing::error!(run_id = %scope.run_id, %error, "checkpoint project lookup failed");

                return;
            }
        };
        let store = ProjectStore::new(&self.inner.root, project);
        let started = Instant::now();
        let job = Job::new(store.clone(), chat, Path::new(cwd), None);
        let taken = self.attempt(job, START_WAIT).await;
        let start = match &taken {
            Ok(done) => Ok(done.taken.tree.clone()),
            Err(fail) => Err(reason_of(fail)),
        };
        let live = Live {
            store,
            cwd: PathBuf::from(cwd),
            start,
        };

        self.runs().insert(scope.run_id, live.clone());

        let built = build(CheckpointKind::Start, taken.map(|done| done.taken), None);

        self.record(Subject::from(scope), built, started).await;
        self.settle_unfinished(scope, live);
    }

    /* every outcome; a run with no start saved nothing to compare */
    pub async fn capture_end(&self, scope: &RunScope) {
        let Some(live) = self.runs().remove(&scope.run_id) else {
            return;
        };
        let started = Instant::now();
        let job = Job::new(
            live.store,
            scope.conversation_id,
            &live.cwd,
            live.start.ok(),
        );
        let built = match self.attempt(job, END_WAIT).await {
            Ok(done) => build(CheckpointKind::End, Ok(done.taken), done.summary),
            Err(fail) => build(CheckpointKind::End, Err(fail), None),
        };

        self.record(Subject::from(scope), built, started).await;
    }

    pub(super) async fn record(&self, subject: Subject, built: Built, started: Instant) {
        tracing::info!(
            run_id = %subject.run_id,
            kind = ?built.facts.kind,
            status = ?built.facts.status,
            skipped = built.facts.skipped,
            files = built.facts.files,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "checkpoint captured"
        );

        let new = NewCheckpoint {
            scope_cwd: built.scope_cwd,
            subject,
            facts: built.facts,
            files: built.files,
            skips: built.skips,
        };

        if let Err(error) = self
            .inner
            .store
            .write(move |tx| insert_checkpoint(tx, new))
            .await
        {
            tracing::error!(run_id = %subject.run_id, %error, "checkpoint row not recorded");
        }
    }

    /* turns whose start is saved and whose end is not yet */
    pub(super) fn running(&self) -> HashSet<RunId> {
        self.runs().keys().copied().collect()
    }

    pub(super) fn chat_lock(&self, chat: ConversationId) -> Arc<AsyncMutex<()>> {
        self.chats().entry(chat).or_default().clone()
    }

    fn runs(&self) -> MutexGuard<'_, HashMap<RunId, Live>> {
        self.inner
            .runs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn chats(&self) -> MutexGuard<'_, HashMap<ConversationId, Arc<AsyncMutex<()>>>> {
        self.inner
            .chats
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn reason_of(fail: &CaptureFail) -> CheckpointReason {
    match fail {
        CaptureFail::NotGit => CheckpointReason::NotGit,
        CaptureFail::TimedOut => CheckpointReason::TimedOut,
        CaptureFail::Failed(_) => CheckpointReason::Failed,
    }
}

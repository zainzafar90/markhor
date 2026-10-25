use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use zenro_contract::ids::ProjectId;

use crate::checkpoint::busy::active_run_sharing_folder;
use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::prune_rows::{drop_oldest, project_chats, project_path, trees_to_keep};
use crate::checkpoint::rows::chat_project;
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::git::command::ToolError;
use crate::op_error::OpError;
use crate::run::record::RunScope;

/* proposal: 1 GiB of store per project */
pub const STORE_CAP_BYTES: u64 = 1024 * 1024 * 1024;
const PRUNE_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const SWEEP_BUDGET: Duration = Duration::from_secs(600);
const MARKER: &str = "pruned-at";
const MAX_ROUNDS: usize = 4;

impl Checkpoints {
    /* the run is recorded as ended, so its own folder reads idle */
    pub async fn run_settled(&self, scope: &RunScope) {
        let chat = scope.conversation_id;

        match self
            .inner
            .store
            .read(move |conn| chat_project(conn, chat))
            .await
        {
            Ok(Some(project)) => {
                self.schedule_prune(project, ProjectStore::new(&self.inner.root, project));
            }
            Ok(None) => {}
            Err(error) => tracing::error!(%chat, %error, "checkpoint project lookup failed"),
        }
    }

    /* at most daily, never while a run is active, only inside the store */
    pub(super) fn schedule_prune(&self, project: ProjectId, store: ProjectStore) {
        if !due(&store) {
            return;
        }

        let this = self.clone();

        tokio::spawn(async move {
            if let Err(error) = this.prune(project, &store, STORE_CAP_BYTES).await {
                tracing::error!(%project, %error, "checkpoint store prune failed");
            }
        });
    }

    pub(super) async fn prune(
        &self,
        project: ProjectId,
        store: &ProjectStore,
        cap: u64,
    ) -> Result<(), OpError> {
        let path = self
            .inner
            .store
            .read(move |conn| project_path(conn, project))
            .await?;

        if active_run_sharing_folder(&self.inner.store, Path::new(&path))
            .await?
            .is_some()
        {
            return Ok(());
        }

        let chats = self
            .inner
            .store
            .read(move |conn| project_chats(conn, project))
            .await?;
        let locks: Vec<_> = chats.iter().map(|chat| self.chat_lock(*chat)).collect();
        let mut _held = Vec::new();

        for lock in locks {
            _held.push(lock.lock_owned().await);
        }

        let mut round = 0;

        loop {
            self.sweep(project, store).await?;

            if store.size() <= cap || round >= MAX_ROUNDS {
                break;
            }

            round += 1;

            let live = self
                .inner
                .store
                .read(move |conn| trees_to_keep(conn, project))
                .await?;
            let quarter = (live.len() / 4).max(1);

            self.inner
                .store
                .write(move |tx| drop_oldest(tx, project, quarter))
                .await?;
        }

        touch_marker(store);

        Ok(())
    }

    /* reachable = kept turns, open restores and each chat's live index */
    async fn sweep(&self, project: ProjectId, store: &ProjectStore) -> Result<(), OpError> {
        let mut keep = self
            .inner
            .store
            .read(move |conn| trees_to_keep(conn, project))
            .await?;

        keep.extend(index_trees(store).await);

        let env = GitEnv::bare(store.dir());
        let deadline = Deadline::after(SWEEP_BUDGET);

        pin_refs(&env, &keep, "update", deadline)
            .await
            .map_err(unreachable)?;

        let swept = env
            .ok(&["gc", "--prune=now", "--quiet"], None, deadline)
            .await;

        pin_refs(&env, &keep, "delete", deadline)
            .await
            .map_err(unreachable)?;
        swept.map(|_| ()).map_err(unreachable)
    }
}

/* each chat index, as a tree; one that cannot be read is dropped and reseeded */
async fn index_trees(store: &ProjectStore) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(store.dir().join("index")) else {
        return Vec::new();
    };
    let mut trees = Vec::new();

    for entry in entries.flatten() {
        let env = GitEnv::new(store.dir(), store.dir(), &entry.path());

        match env
            .ok(&["write-tree"], None, Deadline::after(SWEEP_BUDGET))
            .await
        {
            Ok(out) => trees.push(String::from_utf8_lossy(&out).trim().to_owned()),
            Err(error) => {
                tracing::warn!(%error, "checkpoint index unreadable; it will be rebuilt");

                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    trees
}

async fn pin_refs(
    env: &GitEnv,
    trees: &[String],
    verb: &str,
    deadline: Deadline,
) -> Result<(), ToolError> {
    let lines: String = trees
        .iter()
        .enumerate()
        .map(|(at, tree)| match verb {
            "update" => format!("update refs/keep/{at} {tree}\n"),
            _ => format!("delete refs/keep/{at}\n"),
        })
        .collect();

    env.ok(
        &["update-ref", "--stdin"],
        Some(lines.into_bytes()),
        deadline,
    )
    .await
    .map(|_| ())
}

fn unreachable(error: ToolError) -> OpError {
    OpError::Persistence(format!("checkpoint sweep: {error}"))
}

/* a store with no marker is new; start its day now */
fn due(store: &ProjectStore) -> bool {
    let marker = marker(store);

    match std::fs::metadata(&marker).and_then(|meta| meta.modified()) {
        Ok(at) => SystemTime::now()
            .duration_since(at)
            .is_ok_and(|age| age >= PRUNE_EVERY),
        Err(_) => {
            touch_marker(store);

            false
        }
    }
}

fn marker(store: &ProjectStore) -> PathBuf {
    store.dir().join(MARKER)
}

fn touch_marker(store: &ProjectStore) {
    if let Err(error) = std::fs::write(marker(store), b"") {
        tracing::warn!(%error, "checkpoint prune marker not written");
    }
}

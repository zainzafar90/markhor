use std::path::PathBuf;

use zenro_contract::ids::ProjectId;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::prune_pin::{
    SWEEP_BUDGET, due, index_trees, pin_refs, touch_marker, unreachable,
};
use crate::checkpoint::prune_rows::{drop_oldest, project_chats, project_path, trees_to_keep};
use crate::checkpoint::rows::chat_project;
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::dispatch::folder_run_active::run_active_sharing_folder;
use crate::op_error::OpError;
use crate::run::record::RunScope;

/* proposal: 1 GiB of store per project */
pub const STORE_CAP_BYTES: u64 = 1024 * 1024 * 1024;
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

        let folder = PathBuf::from(&path);
        let busy = self
            .inner
            .store
            .read(move |conn| run_active_sharing_folder(conn, &folder))
            .await?;

        if busy {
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

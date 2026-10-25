use std::path::{Path, PathBuf};
use std::time::Duration;

use uuid::Uuid;

use zenro_adapter_fake::{Barriers, Point};
use zenro_contract::ids::ConversationId;

use crate::checkpoint::git::Deadline;
use crate::checkpoint::git::GitEnv;
use crate::checkpoint::restore_files::{delete_path, write_blobs};
use crate::checkpoint::restore_guard::{Wanted, log_put_back, refuse_if_busy, unavailable};
use crate::checkpoint::restore_log::{
    chat_place, find_restore, latest_checkpoint, restores_in, settle_restore,
};
use crate::checkpoint::restore_tree::{Entry, entries};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::op_error::OpError;

const PUT_BACK_BUDGET: Duration = Duration::from_secs(30);

/* deletes first, so a crash between the two halves is a real mid-state */
pub async fn apply(
    store: &ProjectStore,
    root: &Path,
    wanted: Wanted,
    barriers: Option<&Barriers>,
) -> std::io::Result<()> {
    let (writes, deletes): (Wanted, Wanted) =
        wanted.into_iter().partition(|(_, source)| source.is_some());

    for (path, _) in &deletes {
        delete_path(root, path)?;
    }

    if let Some(barriers) = barriers {
        barriers.reach(Point::MidRestore).await;
    }

    let blobs: Vec<(String, Entry)> = writes
        .into_iter()
        .filter_map(|(path, source)| source.map(|entry| (path, entry)))
        .collect();
    let env = GitEnv::bare(store.dir());

    write_blobs(&env, root, &blobs).await
}

impl Checkpoints {
    /* offered until the next turn starts in that chat */
    pub async fn undo(&self, chat: ConversationId, request_id: Uuid) -> Result<u64, OpError> {
        let id = request_id.to_string();
        let seen = id.clone();
        let found = self.inner.store.read(move |conn| {
            let row = find_restore(conn, &seen)?;
            let latest = latest_checkpoint(conn, chat)?;
            let place = chat_place(conn, chat)?;

            Ok((row, latest, place))
        });
        let (row, latest, (cwd, project)) = found.await?;
        let Some(row) = row.filter(|row| row.conversation_id == chat) else {
            return Err(OpError::not_found("no such restore in this chat"));
        };

        if row.state != "done" || row.after_checkpoint != latest {
            return Err(unavailable(
                "a turn started since, so this restore can no longer be undone",
            ));
        }

        let root = PathBuf::from(cwd);

        refuse_if_busy(self, &root).await?;

        let _held = self.chat_lock(chat).lock_owned().await;
        let store = ProjectStore::new(&self.inner.root, project);

        self.put_back(&store, &root, &row.safety_tree, &row.paths)
            .await?;
        self.settle(&id, "undone", None).await?;

        Ok(row.paths.len() as u64)
    }

    /* boot: a restore that never finished goes back to how it was */
    pub async fn recover(&self) -> Result<usize, OpError> {
        let open = self
            .inner
            .store
            .read(|conn| restores_in(conn, "started", None))
            .await?;

        for row in &open {
            let chat = row.conversation_id;
            let place = self
                .inner
                .store
                .read(move |conn| chat_place(conn, chat))
                .await;

            match place {
                Ok((cwd, project)) if Path::new(&cwd).is_dir() => {
                    let store = ProjectStore::new(&self.inner.root, project);

                    let back = self.put_back(&store, Path::new(&cwd), &row.safety_tree, &row.paths);

                    log_put_back(back.await);
                }
                _ => {
                    tracing::warn!(restore_id = %row.restore_id, "restore folder gone; nothing to put back")
                }
            }

            self.settle(&row.restore_id, "recovered", None).await?;
        }

        Ok(open.len())
    }

    pub(super) async fn put_back(
        &self,
        store: &ProjectStore,
        root: &Path,
        tree: &str,
        paths: &[String],
    ) -> Result<(), OpError> {
        let bare = GitEnv::bare(store.dir());
        let deadline = Deadline::after(PUT_BACK_BUDGET);
        let found = entries(&bare, tree, paths, deadline)
            .await
            .map_err(|error| unavailable(&format!("the safety snapshot is unreadable: {error}")))?;
        let wanted = paths
            .iter()
            .map(|path| (path.clone(), found.get(path).cloned()))
            .collect();

        apply(store, root, wanted, None)
            .await
            .map_err(|error| unavailable(&format!("could not put files back: {error}")))
    }

    pub(super) async fn settle(
        &self,
        id: &str,
        state: &'static str,
        after: Option<i64>,
    ) -> Result<(), OpError> {
        let id = id.to_owned();

        self.inner
            .store
            .write(move |tx| settle_restore(tx, &id, state, after))
            .await
    }
}

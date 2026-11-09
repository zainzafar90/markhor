use std::path::{Path, PathBuf};
use std::time::Duration;

use uuid::Uuid;

use markhor_adapter_fake::{Barriers, Point};
use markhor_contract::ids::ConversationId;

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::git::Deadline;
use crate::checkpoint::git::GitEnv;
use crate::checkpoint::restore_files::write_blobs;
use crate::checkpoint::restore_guard::{Wanted, refuse_if_busy};
use crate::checkpoint::restore_log::{
    RestoreRow, chat_place, find_restore, latest_checkpoint, settle_restore,
};
use crate::checkpoint::restore_names::Names;
use crate::checkpoint::restore_tree::{Entry, entries};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::files::write_remove::remove_file;
use crate::op_error::OpError;
use crate::transfer::moves::refuse_if_leaving;

pub(super) const PUT_BACK_BUDGET: Duration = Duration::from_secs(30);

/* deletes first; a crash between is a mid-state */
pub async fn apply(
    store: &ProjectStore,
    root: &Path,
    (wanted, names): (Wanted, &Names),
    barriers: Option<&Barriers>,
) -> std::io::Result<()> {
    let (writes, deletes): (Wanted, Wanted) =
        wanted.into_iter().partition(|(_, source)| source.is_some());

    for (path, _) in &deletes {
        remove_file(root, names.os(path))?;
    }

    if let Some(barriers) = barriers {
        barriers.reach(Point::MidRestore).await;
    }

    let blobs: Vec<(String, Entry)> = writes
        .into_iter()
        .filter_map(|(path, source)| source.map(|entry| (path, entry)))
        .collect();
    let env = GitEnv::bare(store.dir());

    write_blobs(&env, root, (&blobs, names)).await
}

impl Checkpoints {
    /* offered until next turn starts in that chat */
    pub async fn undo(
        &self,
        chat: ConversationId,
        request_id: Uuid,
        barriers: &Barriers,
    ) -> Result<u64, OpError> {
        let id = request_id.to_string();
        let seen = id.clone();
        let (cwd, project) = self
            .inner
            .store
            .read(move |conn| {
                refuse_if_leaving(conn, chat)?;

                chat_place(conn, chat)
            })
            .await?;
        let root = PathBuf::from(cwd);
        let folder = self.hold_folder(&root).await?;
        let found = self.inner.store.read(move |conn| {
            let row = find_restore(conn, &seen)?;
            let latest = latest_checkpoint(conn, chat)?;
            Ok((row, latest))
        });
        let (row, latest) = found.await?;
        let Some(row) = row.filter(|row| row.conversation_id == chat) else {
            return Err(OpError::not_found("no such restore in this chat"));
        };

        crate::checkpoint::restore_scope::validate_scope(
            &root,
            row.root_cwd.as_deref(),
            Deadline::after(PUT_BACK_BUDGET),
        )
        .await?;

        if row.state != "done" || row.after_checkpoint != latest {
            return Err(checkpoint_unavailable(
                "a turn started since, so this restore can no longer be undone",
            ));
        }

        refuse_if_busy(self, &root).await?;

        let _held = self.chat_lock(chat).lock_owned().await;
        let store = ProjectStore::new(&self.inner.root, project);
        let _store = self.read_store(&store).await;

        barriers.reach(Point::AfterUndoHold).await;
        self.inner
            .store
            .read(move |conn| refuse_if_leaving(conn, chat))
            .await?;
        barriers.reach(Point::AfterUndoCheck).await;
        self.settle(&id, "undoing", None).await?;

        let undone = async {
            self.put_back(&store, &root, &row, Some(barriers)).await?;
            self.settle(&id, "undone", None).await
        }
        .await;

        if let Err(error) = undone {
            self.retain_repair_guard(folder);

            return Err(error);
        }

        barriers.reach(Point::AfterRestore).await;

        Ok(row.paths.len() as u64)
    }

    pub(super) async fn put_back(
        &self,
        store: &ProjectStore,
        root: &Path,
        row: &RestoreRow,
        barriers: Option<&Barriers>,
    ) -> Result<(), OpError> {
        let bare = GitEnv::bare(store.dir());
        let deadline = Deadline::after(PUT_BACK_BUDGET);
        let mut found = entries(&bare, &row.safety_tree, (&row.paths, &row.names), deadline)
            .await
            .map_err(|error| {
                checkpoint_unavailable(&format!("the safety snapshot is unreadable: {error}"))
            })?;
        for (path, entry) in &mut found {
            entry.access_mode = row.safety_modes.get(path).copied();
        }

        let wanted = row
            .paths
            .iter()
            .map(|path| (path.clone(), found.get(path).cloned()))
            .collect();

        apply(store, root, (wanted, &row.names), barriers)
            .await
            .map_err(|error| checkpoint_unavailable(&format!("could not put files back: {error}")))
    }

    pub(super) async fn settle(
        &self,
        id: &str,
        state: &'static str,
        after: Option<i64>,
    ) -> Result<(), OpError> {
        let id = id.to_owned();
        let meta = self.inner.store.meta();

        self.inner
            .store
            .write(move |tx| {
                settle_restore(tx, &id, state, after)?;

                crate::rewind::settlement::settle_rewind(tx, meta, &id, state)
            })
            .await
    }
}

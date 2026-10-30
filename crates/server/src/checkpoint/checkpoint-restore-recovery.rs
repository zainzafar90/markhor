use std::path::{Path, PathBuf};

use markhor_adapter_fake::Barriers;
use markhor_contract::ids::ProjectId;

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::git::Deadline;
use crate::checkpoint::restore_log::{RestoreRow, chat_place, restores_in};
use crate::checkpoint::restore_scope::validate_scope;
use crate::checkpoint::restore_steps::PUT_BACK_BUDGET;
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::op_error::OpError;

impl Checkpoints {
    /* boot: a restore that never finished goes back to how it was */
    pub async fn recover(&self, barriers: &Barriers) -> Result<usize, OpError> {
        let open = self
            .inner
            .store
            .read(|conn| {
                let mut rows = restores_in(conn, "started", None)?;

                rows.extend(restores_in(conn, "undoing", None)?);

                Ok(rows)
            })
            .await?;
        let mut repaired = 0;

        /* one unrepairable row must not stop boot */
        for row in &open {
            match self.recover_row(row, barriers).await {
                Ok(()) => repaired += 1,
                Err(error) => tracing::error!(
                    restore_id = %row.restore_id,
                    conversation_id = %row.conversation_id,
                    %error,
                    "restore recovery failed; its folder stays blocked"
                ),
            }
        }

        Ok(repaired)
    }

    async fn recover_row(&self, row: &RestoreRow, barriers: &Barriers) -> Result<(), OpError> {
        let chat = row.conversation_id;
        let (cwd, project) = self
            .inner
            .store
            .read(move |conn| chat_place(conn, chat))
            .await?;
        let root = PathBuf::from(row.root_cwd.clone().unwrap_or(cwd));
        let folder = self.hold_folder(&root).await?;
        let repaired = self.repair(&root, project, row, barriers).await;

        if repaired.is_err() {
            self.retain_repair_guard(folder);
        }

        repaired
    }

    async fn repair(
        &self,
        root: &Path,
        project: ProjectId,
        row: &RestoreRow,
        barriers: &Barriers,
    ) -> Result<(), OpError> {
        validate_scope(
            root,
            row.root_cwd.as_deref(),
            Deadline::after(PUT_BACK_BUDGET),
        )
        .await?;

        if !root.is_dir() {
            return Err(checkpoint_unavailable(
                "restore folder is gone; recovery is incomplete",
            ));
        }

        let store = ProjectStore::new(&self.inner.root, project);

        self.put_back(&store, root, row, Some(barriers)).await?;

        let state = if row.state == "undoing" {
            "undone"
        } else {
            "recovered"
        };

        self.settle(&row.restore_id, state, None).await
    }
}

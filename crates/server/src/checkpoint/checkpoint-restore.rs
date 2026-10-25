use uuid::Uuid;
use zenro_adapter_fake::Barriers;
use zenro_contract::ids::{ConversationId, RunId};

use crate::checkpoint::git::Deadline;
use crate::checkpoint::restore_guard::{log_put_back, pick, refuse_if_busy, replayed, unavailable};
use crate::checkpoint::restore_log::{RestoreRow, find_restore, insert_restore, latest_checkpoint};
use crate::checkpoint::restore_steps::apply;
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::snapshot::capture;
use crate::op_error::OpError;

const SAFETY_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

impl Checkpoints {
    /* a safety snapshot first; any failure puts the files back */
    pub async fn restore(
        &self,
        chat: ConversationId,
        run: RunId,
        request_id: Uuid,
        paths: Vec<String>,
        barriers: &Barriers,
    ) -> Result<u64, OpError> {
        let id = request_id.to_string();
        let seen = id.clone();

        if let Some(done) = self
            .inner
            .store
            .read(move |conn| find_restore(conn, &seen))
            .await?
        {
            return replayed(&done);
        }

        let plan = self.plan(chat, run).await?;
        let wanted = pick(&plan, &paths)?;

        refuse_if_busy(self, &plan.root).await?;

        let _held = self.chat_lock(chat).lock_owned().await;
        let safety = capture(
            &plan.store,
            chat,
            &plan.root,
            Deadline::after(SAFETY_BUDGET),
        )
        .await
        .map_err(|_| unavailable("a safety snapshot could not be taken; nothing was changed"))?;
        let row = RestoreRow {
            restore_id: id.clone(),
            conversation_id: chat,
            state: "started".to_owned(),
            safety_tree: safety.tree.clone(),
            after_checkpoint: 0,
            paths: paths.clone(),
        };

        self.inner
            .store
            .write(move |tx| insert_restore(tx, &row, run))
            .await?;
        refuse_if_busy(self, &plan.root).await?;

        if let Err(error) = apply(&plan.store, &plan.root, wanted, Some(barriers)).await {
            tracing::error!(conversation_id = %chat, %error, "restore failed; putting files back");
            log_put_back(
                self.put_back(&plan.store, &plan.root, &safety.tree, &paths)
                    .await,
            );
            self.settle(&id, "recovered", None).await?;

            return Err(unavailable(
                "the restore failed; files were put back as they were",
            ));
        }

        let latest = self
            .inner
            .store
            .read(move |conn| latest_checkpoint(conn, chat))
            .await?;

        self.settle(&id, "done", Some(latest)).await?;

        Ok(paths.len() as u64)
    }
}

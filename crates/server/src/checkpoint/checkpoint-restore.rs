use markhor_adapter_fake::Barriers;
use markhor_contract::checkpoint::RestoreSelection;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use uuid::Uuid;

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::git::Deadline;
use crate::checkpoint::restore_guard::{pick, refuse_if_busy, replayed};
use crate::checkpoint::restore_log::{
    RestoreRow, chat_place, find_restore, insert_restore, latest_checkpoint,
};
use crate::checkpoint::restore_purpose::RestorePurpose;
use crate::checkpoint::restore_safety::save_selected;
use crate::checkpoint::restore_steps::apply;
use crate::checkpoint::service::Checkpoints;
use crate::op_error::OpError;
use crate::transfer::moves::refuse_if_leaving;

const SAFETY_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

impl Checkpoints {
    /* safety snapshot first; any failure restores the files */
    pub async fn restore(
        &self,
        chat: ConversationId,
        run: RunId,
        request_id: Uuid,
        selected: Vec<RestoreSelection>,
        barriers: &Barriers,
    ) -> Result<u64, OpError> {
        self.restore_request(
            chat,
            RestorePurpose::Files { run, request_id },
            selected,
            barriers,
        )
        .await
    }

    pub async fn restore_request(
        &self,
        chat: ConversationId,
        purpose: RestorePurpose,
        selected: Vec<RestoreSelection>,
        barriers: &Barriers,
    ) -> Result<u64, OpError> {
        let (run, request_id) = purpose.target();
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

        let (cwd, _) = self
            .inner
            .store
            .read(move |conn| {
                refuse_if_leaving(conn, chat)?;

                chat_place(conn, chat)
            })
            .await?;
        let folder = self.hold_folder(std::path::Path::new(&cwd)).await?;
        let plan = self.plan(chat, run).await?;
        let wanted = pick(&plan, &selected)?;
        let paths: Vec<String> = selected.iter().map(|file| file.path.clone()).collect();

        refuse_if_busy(self, &plan.root).await?;

        let _held = self.chat_lock(chat).lock_owned().await;
        let _store = self.read_store(&plan.store).await;
        let safety = save_selected(
            &plan.store,
            &plan.root,
            (&paths, &plan.range.names),
            Deadline::after(SAFETY_BUDGET),
        )
        .await
        .map_err(|_| {
            checkpoint_unavailable("a safety snapshot could not be taken; nothing was changed")
        })?;

        pick(&self.plan(chat, run).await?, &selected)?;
        let row = RestoreRow {
            restore_id: id.clone(),
            conversation_id: chat,
            state: "started".to_owned(),
            safety_tree: safety.tree,
            root_cwd: Some(cwd),
            safety_modes: safety.modes,
            after_checkpoint: 0,
            paths: paths.clone(),
            names: plan.range.names.clone(),
        };

        let saving = row.clone();

        self.inner
            .store
            .write(move |tx| {
                insert_restore(tx, &saving, run)?;

                purpose.record(tx)
            })
            .await?;
        let applied = async {
            apply(
                &plan.store,
                &plan.root,
                (wanted, &plan.range.names),
                Some(barriers),
            )
            .await
            .map_err(|error| checkpoint_unavailable(&format!("restore failed: {error}")))?;

            let latest = self
                .inner
                .store
                .read(move |conn| latest_checkpoint(conn, chat))
                .await?;

            self.settle(&id, "done", Some(latest)).await
        }
        .await;

        if let Err(error) = applied {
            tracing::error!(conversation_id = %chat, %error, "restore failed; putting files back");

            let repaired = match self.put_back(&plan.store, &plan.root, &row, None).await {
                Ok(()) => self.settle(&id, "recovered", None).await,
                Err(error) => Err(error),
            };

            if let Err(repair) = repaired {
                self.retain_repair_guard(folder);

                return Err(checkpoint_unavailable(&format!(
                    "restore incomplete; folder blocked until recovery: {repair}"
                )));
            }

            return Err(after_put_back(error));
        }

        barriers
            .reach(markhor_adapter_fake::Point::AfterRestore)
            .await;

        Ok(paths.len() as u64)
    }
}

/* settlement refusals keep their code for the client */
fn after_put_back(error: OpError) -> OpError {
    match error.code() {
        ErrorCode::RewindStale | ErrorCode::RunActive => error,
        _ => checkpoint_unavailable("the restore failed; files were put back as they were"),
    }
}

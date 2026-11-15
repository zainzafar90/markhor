use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::conversation_marks::MarkChange;
use markhor_contract::ids::CommandId;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_reads as reads;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_result::Failure;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

impl Session {
    pub fn request_refresh(self: &Arc<Self>, delay_ms: u64) {
        if self.refresh_armed.swap(true, Ordering::AcqRel) {
            return;
        }

        let session = Arc::clone(self);

        self.handle.spawn(async move {
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            session.refresh_armed.store(false, Ordering::Release);

            if let Err(error) = session.refresh_list().await {
                tracing::debug!(class = error.class(), "list refresh failed");
            }
        });
    }

    pub async fn stop_run(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let page = self.guard(&transport, reads::blocks(&transport, id, 1).await)?;
        let run = page.active_run.ok_or(CoreError::NotPending)?;
        let command = SubmitCommand {
            command_id: CommandId::new_v7(),
            kind: CommandKind::Interrupt,
            text: String::new(),
            settings: CommandSettings::default(),
            expected_run_id: Some(run.run_id),
            expected_environment_id: Some(page.environment_id),
            attachments: Vec::new(),
            images_as_files: false,
            skip_idle_compaction: false,
            retry_of: None,
        };
        let outcome = retry_idempotent(
            || writes::submit_command(&transport, id, &command),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        self.request_refresh(0);

        match outcome {
            RetryOutcome::Ok(_) => Ok(()),
            RetryOutcome::Unauthorized => {
                self.guard(&transport, Err::<(), _>(Failure::Unauthorized))
            }
            RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => {
                self.guard(&transport, Err::<(), _>(failure))
            }
        }
    }

    pub async fn mark_seen(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let seq = self.lock().chat(chat).map_or(0, |each| each.output_seq);

        self.mark(chat, MarkChange::Seen { seq }, ticket).await
    }

    pub async fn mark(
        self: &Arc<Self>,
        chat: &str,
        change: MarkChange,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;

        let reply = self.guard(&transport, writes::mark(&transport, id, &change).await)?;

        self.lock().apply_marks(id, reply.marks);
        self.request_refresh(0);

        Ok(())
    }
}

use std::sync::Arc;
use std::time::Duration;

use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::CommandId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_send::run_id;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_run_check::check_run;
use crate::chat::chat_sinks::run_guard;
use crate::ffi::ffi_error::CoreError;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

impl ChatCtx {
    pub async fn stop_real(self: &Arc<Self>, expected: &str) -> Result<(), CoreError> {
        let transport = self.pinned()?;
        let chat = self.chat_id()?;
        let run = run_id(expected)?;

        {
            let mut state = self.lock();

            check_run(&state, Some(expected))?;

            if state.stopping {
                return Err(CoreError::NotPending);
            }

            state.stopping = true;
        }

        self.changed(&[ChatChange::Header, ChatChange::Composer]);

        let command = SubmitCommand {
            command_id: CommandId::new_v7(),
            kind: CommandKind::Interrupt,
            text: String::new(),
            settings: CommandSettings::default(),
            expected_run_id: Some(run),
            expected_environment_id: self.session.lock().environment_id,
            attachments: Vec::new(),
            images_as_files: false,
            skip_idle_compaction: false,
            retry_of: None,
        };

        let outcome = retry_idempotent(
            || writes::submit_command(&transport, chat, &command),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        let result = match outcome {
            RetryOutcome::Ok(_) => Ok(()),
            RetryOutcome::Unauthorized => self.session.guard(
                &transport,
                Err::<(), _>(crate::wire::wire_result::Failure::Unauthorized),
            ),
            RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => {
                match run_guard(&failure) {
                    Some(changed) => Err(changed),
                    None => self.session.guard(&transport, Err::<(), _>(failure)),
                }
            }
        };

        if result.is_err() {
            self.lock().stopping = false;
            self.changed(&[ChatChange::Header, ChatChange::Composer]);
        }

        result
    }
}

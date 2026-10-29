use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::command::{CommandStatus, SubmitCommand};
use zenro_contract::event::ResolveAction;
use zenro_contract::ids::{CommandId, RunId};
use zenro_contract::queue_edit::SteerQueued;

use crate::chat::chat_composer::{Facts, steer_item_gate};
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_run_check::require_run;
use crate::chat::chat_sinks::run_guard;
use crate::chat::chat_state::Queued;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::SteerAvailability;
use crate::session::session_core::Pinned;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_result::ApiResult;

/* the queued messages the server holds, in queue order */
pub fn queued_items(state: &crate::chat::chat_state::ChatState) -> Vec<Queued> {
    let mut items: Vec<Queued> = state.queued.iter().map(clone_queued).collect();

    for block in state
        .live
        .blocks
        .ordered()
        .filter(|block| block.rewound.is_none())
    {
        if let BlockKind::UserText {
            text,
            status: CommandStatus::Queued,
            attachments,
            ..
        } = &block.kind
        {
            items.push(Queued {
                command_id: block
                    .command_id
                    .map(|id| id.to_string())
                    .unwrap_or_default(),
                text: text.clone(),
                attachments: attachments
                    .iter()
                    .map(|each| each.attachment_id.to_string())
                    .collect(),
            });
        }
    }

    items
}

fn clone_queued(item: &Queued) -> Queued {
    Queued {
        command_id: item.command_id.clone(),
        text: item.text.clone(),
        attachments: item.attachments.clone(),
    }
}

impl ChatCtx {
    /* a run mismatch is RunChanged; a 401 unpairs */
    pub fn settle<T>(&self, transport: &Pinned, result: ApiResult<T>) -> Result<T, CoreError> {
        match result {
            Ok(value) => Ok(value),
            Err(failure) => match run_guard(&failure) {
                Some(changed) => Err(changed),
                None => self.session.guard(transport, Err(failure)),
            },
        }
    }

    pub async fn call_resolve(&self, id: CommandId, verb: ResolveAction) -> Result<(), CoreError> {
        let transport = self.pinned()?;
        let result = api::resolve_command(&transport, id, verb).await;

        self.settle(&transport, result).map(|_| ())
    }

    /* a queued message leaves the queue; the event removes its row */
    pub fn remove_queued_real(self: &Arc<Self>, command_id: &str) -> Result<(), CoreError> {
        self.fence()?;

        if !queued_items(&self.lock())
            .iter()
            .any(|item| item.command_id == command_id)
        {
            return Err(CoreError::NotPending);
        }

        let id = parse(command_id)?;
        let weak = Arc::downgrade(self);

        self.spawn(async move {
            let Some(ctx) = weak.upgrade() else {
                return;
            };
            let sent = ctx.call_resolve(id, ResolveAction::Cancel).await;

            if let Err(error) = sent {
                tracing::debug!(class = error.class(), "could not remove a queued message");
                ctx.reload();
            }
        });

        Ok(())
    }

    pub async fn send_now_real(
        self: &Arc<Self>,
        facts: &Facts,
        command_id: &str,
        expected: Option<String>,
    ) -> Result<(), CoreError> {
        self.fence()?;

        let (text, run) = {
            let state = self.lock();

            require_run(&state, expected.as_deref())?;

            let items = queued_items(&state);
            let item = items
                .iter()
                .find(|item| item.command_id == command_id)
                .ok_or(CoreError::NotPending)?;

            match steer_item_gate(&state, facts, item) {
                SteerAvailability::Ready { run_id } => (item.text.clone(), run_id),
                SteerAvailability::Off { reason } => return Err(CoreError::Invalid { reason }),
                SteerAvailability::Hidden { .. } => return Err(CoreError::RunChanged),
            }
        };
        let body = SteerQueued {
            expected_run_id: parse_run(&run)?,
            expected_environment_id: self.session.lock().environment_id,
            text,
        };
        let id = parse(command_id)?;

        {
            let transport = self.pinned()?;
            let result = api::steer_queued(&transport, id, &body).await;

            self.settle(&transport, result).map(|_| ())
        }
    }
}

pub fn fresh(
    text: String,
    attachments: Vec<zenro_contract::ids::AttachmentId>,
    environment: Option<zenro_contract::ids::EnvironmentId>,
) -> SubmitCommand {
    SubmitCommand {
        command_id: CommandId::new_v7(),
        kind: zenro_contract::command::CommandKind::QueueNext,
        text,
        settings: zenro_contract::command::CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: environment,
        attachments,
        images_as_files: false,
    }
}

pub fn parse(text: &str) -> Result<CommandId, CoreError> {
    uuid::Uuid::parse_str(text)
        .map(CommandId)
        .map_err(|_| CoreError::invalid("the message id is not valid"))
}

pub fn parse_run(text: &str) -> Result<RunId, CoreError> {
    uuid::Uuid::parse_str(text)
        .map(RunId)
        .map_err(|_| CoreError::RunChanged)
}

pub fn invalid() -> CoreError {
    CoreError::invalid("that does not apply to this message")
}

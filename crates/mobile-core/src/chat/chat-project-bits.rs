use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::RunEndStatus;
use markhor_contract::question::AgentQuestion;
use markhor_contract::run_end::EndReason;

use crate::ffi::ffi_records_ask::{QuestionChoice, QuestionItem};
use crate::ffi::ffi_records_chat::{AttachmentView, RunEndKind, SendState};
use crate::wire::wire_redact::without_secrets;

/* bound: an older build already replaced this command */
pub fn send_state(status: CommandStatus, bound: bool) -> SendState {
    match status {
        CommandStatus::Queued => SendState::Queued,
        CommandStatus::Steering => SendState::Steering,
        CommandStatus::Failed => SendState::Failed,
        CommandStatus::Interrupted => SendState::Interrupted,
        CommandStatus::DispatchUnknown if bound => SendState::UnknownReplaced,
        CommandStatus::DispatchUnknown => SendState::DispatchUnknown,
        CommandStatus::Cancelled => SendState::Cancelled,
        _ => SendState::Sent,
    }
}

pub fn view(attachment: &AttachmentRef) -> AttachmentView {
    AttachmentView {
        attachment_id: attachment.attachment_id.to_string(),
        name: attachment.name.clone(),
        mime: attachment.mime.clone(),
        is_image: attachment.kind == AttachmentKind::Image,
        size: attachment.size,
    }
}

pub fn items(questions: &[AgentQuestion]) -> Vec<QuestionItem> {
    questions
        .iter()
        .map(|item| QuestionItem {
            id: item.id.clone(),
            header: item.header.clone(),
            question: item.question.clone(),
            options: item
                .options
                .iter()
                .map(|o| QuestionChoice {
                    label: o.label.clone(),
                    description: o.description.clone(),
                })
                .collect(),
            multi_select: item.multi_select,
            allow_other: item.allow_other,
        })
        .collect()
}

pub fn ended(
    status: RunEndStatus,
    error: &Option<String>,
    reason: Option<EndReason>,
) -> (RunEndKind, String) {
    let why = match reason {
        Some(EndReason::RateLimit) => Some("Rate limited"),
        Some(EndReason::UsageLimit) => Some("Usage limit reached"),
        Some(EndReason::Overloaded) => Some("The agent is overloaded"),
        Some(EndReason::SignedOut) => Some("The agent is signed out"),
        Some(EndReason::ContextFull) => Some("The context is full"),
        Some(EndReason::Aborted) | None => None,
    };

    match status {
        RunEndStatus::Completed => (RunEndKind::Completed, "Finished".to_owned()),
        RunEndStatus::Interrupted => (RunEndKind::Stopped, "Stopped".to_owned()),
        RunEndStatus::Failed => {
            let text = why
                .map(str::to_owned)
                .or_else(|| error.as_deref().map(without_secrets));

            (
                RunEndKind::Failed,
                text.unwrap_or_else(|| "Failed".to_owned()),
            )
        }
    }
}

pub fn tokens(count: Option<u64>) -> String {
    count.map_or("?".to_owned(), |each| format!("{}k", each.div_ceil(1000)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cancelled_message_keeps_a_row_marked_cancelled() {
        assert_eq!(
            send_state(CommandStatus::Cancelled, false),
            SendState::Cancelled
        );
        assert_eq!(send_state(CommandStatus::Completed, false), SendState::Sent);
    }

    #[test]
    fn interrupted_and_replaced_commands_have_their_own_states() {
        assert_eq!(
            send_state(CommandStatus::Interrupted, false),
            SendState::Interrupted
        );
        assert_eq!(
            send_state(CommandStatus::DispatchUnknown, true),
            SendState::UnknownReplaced
        );
    }
}

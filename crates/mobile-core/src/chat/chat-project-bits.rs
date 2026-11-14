use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::RunEndStatus;
use markhor_contract::question::AgentQuestion;
use markhor_contract::reconcile::{ReconcileOutcome, RecoveryNote};
use markhor_contract::run_end::EndReason;

use crate::chat::chat_upload_phase::UploadPhase;
use crate::ffi::ffi_records_ask::{QuestionChoice, QuestionItem};
use crate::ffi::ffi_records_chat::{AttachmentView, RunEndKind, SendState};
use crate::wire::wire_redact::without_secrets;

pub fn send_state(status: CommandStatus) -> SendState {
    match status {
        CommandStatus::Queued => SendState::Queued,
        CommandStatus::Steering => SendState::Steering,
        CommandStatus::Failed => SendState::Failed,
        CommandStatus::Interrupted => SendState::Interrupted,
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
        upload: UploadPhase::Ready,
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

/* mirrors the web's recovery lines */
pub fn recovery_lines(note: Option<&RecoveryNote>, status: CommandStatus) -> Vec<String> {
    let Some(note) = note else {
        return Vec::new();
    };

    match note.outcome {
        ReconcileOutcome::NotStarted => {
            vec!["Never reached the agent (checked its history)".to_owned()]
        }
        ReconcileOutcome::Completed => vec![
            "Finished while Markhor was down (recovered from the agent's history)".to_owned(),
            note.evidence.clone(),
        ],
        ReconcileOutcome::Interrupted => {
            vec![
                "Stopped when Markhor restarted".to_owned(),
                note.evidence.clone(),
            ]
        }
        ReconcileOutcome::Unknown if status == CommandStatus::Cancelled => vec![
            "It may have run before it was cancelled".to_owned(),
            note.evidence.clone(),
        ],
        ReconcileOutcome::Unknown => Vec::new(),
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
        assert_eq!(send_state(CommandStatus::Cancelled), SendState::Cancelled);
        assert_eq!(send_state(CommandStatus::Completed), SendState::Sent);
    }

    #[test]
    fn an_interrupted_command_has_its_own_state() {
        assert_eq!(
            send_state(CommandStatus::Interrupted),
            SendState::Interrupted
        );
    }

    #[test]
    fn completed_and_interrupted_recovery_carry_their_evidence() {
        let note = |outcome| RecoveryNote {
            outcome,
            evidence: "prompt found".to_owned(),
        };

        assert_eq!(
            recovery_lines(
                Some(&note(ReconcileOutcome::Completed)),
                CommandStatus::Completed
            )[1],
            "prompt found"
        );
        assert_eq!(
            recovery_lines(
                Some(&note(ReconcileOutcome::Interrupted)),
                CommandStatus::Completed
            ),
            ["Stopped when Markhor restarted", "prompt found"]
        );
        assert_eq!(
            recovery_lines(
                Some(&note(ReconcileOutcome::NotStarted)),
                CommandStatus::Completed
            )
            .len(),
            1
        );
        assert!(
            recovery_lines(
                Some(&note(ReconcileOutcome::Unknown)),
                CommandStatus::Completed
            )
            .is_empty()
        );
        assert!(recovery_lines(None, CommandStatus::Completed).is_empty());
    }

    #[test]
    fn a_cancelled_unknown_run_keeps_its_note() {
        let note = RecoveryNote {
            outcome: ReconcileOutcome::Unknown,
            evidence: "server restarted".to_owned(),
        };

        assert_eq!(
            recovery_lines(Some(&note), CommandStatus::Cancelled),
            [
                "It may have run before it was cancelled",
                "server restarted"
            ]
        );
        assert!(recovery_lines(Some(&note), CommandStatus::DispatchUnknown).is_empty());
    }
}

use markhor_contract::block::{AttentionKind, ConversationStatus};
use markhor_contract::event::RunEndStatus;

use crate::ffi::ffi_records_inbox::CardStatus;

fn finished(outcome: Option<RunEndStatus>) -> CardStatus {
    match outcome {
        Some(RunEndStatus::Failed) => CardStatus::Failed,
        Some(RunEndStatus::Interrupted) => CardStatus::Stopped,
        Some(RunEndStatus::Completed) | None => CardStatus::Done,
    }
}

pub fn chat_status(
    status: ConversationStatus,
    attention: Option<AttentionKind>,
    unread: bool,
    outcome: Option<RunEndStatus>,
) -> CardStatus {
    match status {
        ConversationStatus::Running => CardStatus::Working,
        ConversationStatus::Queued => CardStatus::Queued,
        ConversationStatus::NeedsAttention => CardStatus::NeedsYou,
        /* a failed turn pauses the queue */
        ConversationStatus::Paused if outcome == Some(RunEndStatus::Failed) => CardStatus::Failed,
        ConversationStatus::Paused => CardStatus::Stopped,
        /* a newer server's status reads as idle */
        ConversationStatus::Idle | ConversationStatus::Unknown if attention.is_some() => {
            CardStatus::NeedsYou
        }
        ConversationStatus::Idle | ConversationStatus::Unknown if unread => finished(outcome),
        ConversationStatus::Idle | ConversationStatus::Unknown => CardStatus::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE: ConversationStatus = ConversationStatus::Idle;

    fn status(
        status: ConversationStatus,
        attention: Option<AttentionKind>,
        unread: bool,
        outcome: Option<RunEndStatus>,
    ) -> CardStatus {
        chat_status(status, attention, unread, outcome)
    }

    #[test]
    fn running_is_working_and_queued_is_queued() {
        let running = status(ConversationStatus::Running, None, false, None);
        let queued = status(ConversationStatus::Queued, None, false, None);

        assert_eq!(running, CardStatus::Working);
        assert_eq!(queued, CardStatus::Queued);
    }

    #[test]
    fn a_chat_that_needs_attention_needs_you_even_when_idle() {
        let waiting = status(
            ConversationStatus::NeedsAttention,
            Some(AttentionKind::Approval),
            false,
            None,
        );

        assert_eq!(waiting, CardStatus::NeedsYou);
        assert_eq!(
            status(IDLE, Some(AttentionKind::Question), false, None),
            CardStatus::NeedsYou
        );
    }

    #[test]
    fn idle_and_unread_is_done_unless_the_last_run_failed_or_was_stopped() {
        let unread = |outcome| status(IDLE, None, true, outcome);

        assert_eq!(unread(None), CardStatus::Done);
        assert_eq!(unread(Some(RunEndStatus::Completed)), CardStatus::Done);
        assert_eq!(unread(Some(RunEndStatus::Failed)), CardStatus::Failed);
        assert_eq!(unread(Some(RunEndStatus::Interrupted)), CardStatus::Stopped);
    }

    #[test]
    fn idle_and_read_is_idle_whatever_the_last_outcome_was() {
        let outcome = Some(RunEndStatus::Failed);

        assert_eq!(status(IDLE, None, false, outcome), CardStatus::Idle);
    }

    #[test]
    fn a_paused_queue_after_a_failed_run_is_failed_otherwise_stopped() {
        let paused = |outcome| status(ConversationStatus::Paused, None, false, outcome);

        assert_eq!(paused(Some(RunEndStatus::Failed)), CardStatus::Failed);
        assert_eq!(paused(Some(RunEndStatus::Interrupted)), CardStatus::Stopped);
        assert_eq!(paused(Some(RunEndStatus::Completed)), CardStatus::Stopped);
        assert_eq!(paused(None), CardStatus::Stopped);
    }

    #[test]
    fn working_and_needs_you_win_over_an_old_failed_outcome() {
        let failed = Some(RunEndStatus::Failed);
        let waiting = status(
            ConversationStatus::NeedsAttention,
            Some(AttentionKind::Approval),
            false,
            failed,
        );

        assert_eq!(
            status(ConversationStatus::Running, None, false, failed),
            CardStatus::Working
        );
        assert_eq!(waiting, CardStatus::NeedsYou);
    }

    #[test]
    fn a_newer_servers_status_reads_as_idle_but_a_waiting_ask_still_shows() {
        let unknown = ConversationStatus::Unknown;

        assert_eq!(status(unknown, None, false, None), CardStatus::Idle);
        assert_eq!(
            status(unknown, Some(AttentionKind::Unknown), false, None),
            CardStatus::NeedsYou
        );
    }
}

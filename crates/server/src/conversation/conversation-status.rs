use crate::command::active::active_statuses;
use markhor_contract::block::{AttentionKind, ConversationStatus};
use rusqlite::Row;

pub struct StatusFacts {
    pub awaiting_answer: bool,
    pub running: bool,
    pub needs_attention: bool,
    pub paused: bool,
    pub queued: bool,
}

/* a pending ask outranks its own running run */
pub fn summarize_status(facts: &StatusFacts) -> ConversationStatus {
    if facts.awaiting_answer {
        return ConversationStatus::NeedsAttention;
    }

    if facts.running {
        return ConversationStatus::Running;
    }

    if facts.needs_attention {
        return ConversationStatus::NeedsAttention;
    }

    if facts.paused {
        return ConversationStatus::Paused;
    }

    if facts.queued {
        return ConversationStatus::Queued;
    }

    ConversationStatus::Idle
}

/* an agent acting on its own reads as Working, never over a queue */
pub fn reads_awake(status: ConversationStatus, awake: bool) -> ConversationStatus {
    match (status, awake) {
        (ConversationStatus::Idle, true) => ConversationStatus::Running,
        _ => status,
    }
}

pub fn attention_kind(
    status: ConversationStatus,
    approval: bool,
    question: bool,
) -> Option<AttentionKind> {
    if status != ConversationStatus::NeedsAttention {
        return None;
    }

    if question {
        return Some(AttentionKind::Question);
    }

    if approval {
        return Some(AttentionKind::Approval);
    }

    Some(AttentionKind::Recovery)
}

/* five columns; table aliased c */
pub const STATUS_COLUMNS: &str = concat!(
    "EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                AND s.status IN ",
    active_statuses!(),
    "),
        EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                AND s.status = 'dispatch_unknown'),
        EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                AND s.status = 'queued'),
        EXISTS (SELECT 1 FROM approvals a WHERE a.conversation_id = c.conversation_id
                AND a.status = 'pending'),
        EXISTS (SELECT 1 FROM questions q WHERE q.conversation_id = c.conversation_id
                AND q.status = 'pending')"
);

pub struct StatusColumns {
    pub running: bool,
    pub unknown: bool,
    pub queued: bool,
    pub approval: bool,
    pub question: bool,
}

impl StatusColumns {
    pub fn read(row: &Row<'_>, first: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            running: row.get(first)?,
            unknown: row.get(first + 1)?,
            queued: row.get(first + 2)?,
            approval: row.get(first + 3)?,
            question: row.get(first + 4)?,
        })
    }

    pub fn facts(&self, paused: bool) -> StatusFacts {
        StatusFacts {
            awaiting_answer: self.approval || self.question,
            running: self.running,
            needs_attention: self.unknown,
            paused,
            queued: self.queued,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns(approval: bool, question: bool, running: bool) -> StatusColumns {
        StatusColumns {
            running,
            unknown: false,
            queued: false,
            approval,
            question,
        }
    }

    #[test]
    fn a_pending_approval_or_question_outranks_a_running_run() {
        for (approval, question) in [(true, false), (false, true)] {
            let facts = columns(approval, question, true).facts(false);

            assert_eq!(summarize_status(&facts), ConversationStatus::NeedsAttention);
        }
    }

    #[test]
    fn awake_turns_only_idle_into_running() {
        use ConversationStatus::{Idle, NeedsAttention, Paused, Queued, Running};

        assert_eq!(reads_awake(Idle, true), Running);
        assert_eq!(reads_awake(Idle, false), Idle);

        for kept in [Queued, Paused, NeedsAttention, Running] {
            assert_eq!(reads_awake(kept, true), kept);
        }
    }

    #[test]
    fn a_pause_is_passed_in_not_read_from_the_columns() {
        let columns = columns(false, false, false);

        assert_eq!(
            summarize_status(&columns.facts(true)),
            ConversationStatus::Paused
        );
        assert_eq!(
            summarize_status(&columns.facts(false)),
            ConversationStatus::Idle
        );
    }
}

use markhor_contract::conversation_marks::{ConversationMarks, MarkChange, Snooze};

use crate::op_error::OpError;

/* the journal as a change lands */
pub struct MarkFacts<'a> {
    pub head: u64,
    pub output_seq: u64,
    pub now: &'a str,
}

/* seen never moves back; until is already normalized */
pub fn next_marks(
    current: &ConversationMarks,
    change: MarkChange,
    facts: &MarkFacts,
) -> Result<ConversationMarks, OpError> {
    let mut next = current.clone();

    match change {
        MarkChange::Seen { seq } => {
            if seq > facts.head {
                return Err(OpError::invalid("seen seq is past the journal head"));
            }

            next.seen_seq = current.seen_seq.max(seq);
        }
        MarkChange::Pin { pinned } => {
            next.pinned = pinned;
        }
        MarkChange::Snooze { until } => {
            if until.as_deref().is_some_and(|until| until <= facts.now) {
                return Err(OpError::invalid("snooze time has passed"));
            }

            next.snooze = Some(Snooze {
                after_seq: facts.output_seq,
                until,
            });
        }
        MarkChange::Wake {} => {
            next.snooze = None;
        }
        MarkChange::AutoResume { auto_resume } => {
            next.auto_resume = auto_resume;
        }
        MarkChange::KeepOnDeck { keep_on_deck } => {
            next.keep_on_deck = keep_on_deck;
        }
        MarkChange::Move { .. } => {
            return Err(OpError::invalid("move is not a plain mark"));
        }
    }

    Ok(next)
}

#[cfg(test)]
#[path = "conversation-marks-rule-tests.rs"]
mod tests;

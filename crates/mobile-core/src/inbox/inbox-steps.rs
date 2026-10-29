use zenro_contract::todo_list::{TodoItem, TodoStatus};
use zenro_contract::turn_diff::{TurnState, TurnSummary};

use crate::ffi::ffi_records_inbox::CardChanges;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Steps {
    pub done: u32,
    pub total: u32,
}

fn count(items: &[TodoItem], keep: impl Fn(&TodoItem) -> bool) -> u32 {
    u32::try_from(items.iter().filter(|item| keep(item)).count()).unwrap_or(u32::MAX)
}

/* an empty list clears the plan */
pub fn steps_of(items: &[TodoItem]) -> Steps {
    Steps {
        done: count(items, |item| item.status == TodoStatus::Completed),
        total: count(items, |_| true),
    }
}

/* the newest turn's diff, when saved and not empty */
pub fn latest_turn_totals(turns: &[TurnSummary]) -> Option<CardChanges> {
    let latest = turns.iter().max_by_key(|turn| turn.number)?;

    if latest.state != TurnState::Ready || latest.added + latest.deleted == 0 {
        return None;
    }

    Some(CardChanges {
        added: u32::try_from(latest.added).unwrap_or(u32::MAX),
        removed: u32::try_from(latest.deleted).unwrap_or(u32::MAX),
    })
}

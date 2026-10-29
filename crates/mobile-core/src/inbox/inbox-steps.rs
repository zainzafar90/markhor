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

#[cfg(test)]
mod tests {
    use zenro_contract::ids::RunId;

    use super::*;

    fn item(status: TodoStatus) -> TodoItem {
        TodoItem {
            id: None,
            text: "step".into(),
            status,
        }
    }

    fn turn(number: u32, state: TurnState, added: u64, deleted: u64) -> TurnSummary {
        TurnSummary {
            run_id: RunId::new_v7(),
            number,
            prompt: String::new(),
            state,
            reason: None,
            files: 1,
            added,
            deleted,
            skipped: 0,
            head_moved: None,
        }
    }

    #[test]
    fn steps_count_completed_of_all_and_an_empty_plan_is_zero() {
        let plan = [
            item(TodoStatus::Completed),
            item(TodoStatus::InProgress),
            item(TodoStatus::Pending),
        ];

        assert_eq!(steps_of(&plan), Steps { done: 1, total: 3 });
        assert_eq!(steps_of(&[]), Steps::default());
    }

    #[test]
    fn only_the_newest_saved_nonempty_turn_gives_totals() {
        let turns = [
            turn(1, TurnState::Ready, 40, 12),
            turn(2, TurnState::Ready, 3, 1),
        ];

        assert_eq!(
            latest_turn_totals(&turns),
            Some(CardChanges {
                added: 3,
                removed: 1
            })
        );
        assert_eq!(
            latest_turn_totals(&[
                turn(1, TurnState::Ready, 40, 12),
                turn(2, TurnState::Running, 0, 0)
            ]),
            None
        );
        assert_eq!(latest_turn_totals(&[turn(1, TurnState::Ready, 0, 0)]), None);
        assert_eq!(latest_turn_totals(&[]), None);
    }
}

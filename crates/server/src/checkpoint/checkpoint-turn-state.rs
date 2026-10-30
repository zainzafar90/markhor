use markhor_contract::checkpoint::{CheckpointReason, CheckpointStatus};
use markhor_contract::turn_diff::TurnState;

/* what one saved side of a turn says about itself */
#[derive(Debug, Clone, Copy)]
pub struct Side {
    pub status: CheckpointStatus,
    pub reason: Option<CheckpointReason>,
    pub has_tree: bool,
    pub standin: bool,
}

/* the one rule for what a turn can show; the reason explains NotSaved */
pub fn turn_state(
    start: Side,
    end: Option<Side>,
    running: bool,
) -> (TurnState, Option<CheckpointReason>) {
    if !start.has_tree {
        return unsaved(start);
    }

    let Some(end) = end else {
        let state = if running {
            TurnState::Running
        } else {
            TurnState::Unfinished
        };

        return (state, None);
    };

    if !end.has_tree {
        return unsaved(end);
    }

    if end.standin {
        return (TurnState::StandIn, None);
    }

    (TurnState::Ready, end.reason)
}

fn unsaved(side: Side) -> (TurnState, Option<CheckpointReason>) {
    if side.status == CheckpointStatus::Dropped {
        return (TurnState::Dropped, None);
    }

    (TurnState::NotSaved, side.reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> Side {
        Side {
            status: CheckpointStatus::Ready,
            reason: None,
            has_tree: true,
            standin: false,
        }
    }

    fn lost(status: CheckpointStatus, reason: CheckpointReason) -> Side {
        Side {
            status,
            reason: Some(reason),
            has_tree: false,
            standin: false,
        }
    }

    #[test]
    fn both_sides_saved_is_ready() {
        assert_eq!(
            turn_state(saved(), Some(saved()), false).0,
            TurnState::Ready
        );
    }

    #[test]
    fn a_missing_start_says_why_it_was_not_saved() {
        let start = lost(CheckpointStatus::Missing, CheckpointReason::NotGit);

        assert_eq!(
            turn_state(start, Some(saved()), false),
            (TurnState::NotSaved, Some(CheckpointReason::NotGit))
        );
    }

    #[test]
    fn a_pruned_side_reads_dropped_not_unsaved() {
        let dropped = Side {
            status: CheckpointStatus::Dropped,
            reason: None,
            has_tree: false,
            standin: false,
        };

        assert_eq!(
            turn_state(dropped, Some(saved()), false).0,
            TurnState::Dropped
        );
        assert_eq!(
            turn_state(saved(), Some(dropped), false).0,
            TurnState::Dropped
        );
    }

    #[test]
    fn no_end_is_running_while_live_and_unfinished_after() {
        assert_eq!(turn_state(saved(), None, true).0, TurnState::Running);
        assert_eq!(turn_state(saved(), None, false).0, TurnState::Unfinished);
    }

    #[test]
    fn an_end_made_from_the_next_start_is_a_stand_in() {
        let end = Side {
            standin: true,
            ..saved()
        };

        assert_eq!(turn_state(saved(), Some(end), false).0, TurnState::StandIn);
    }

    #[test]
    fn a_failed_end_with_a_good_start_is_not_saved() {
        let end = lost(CheckpointStatus::Error, CheckpointReason::Failed);

        assert_eq!(
            turn_state(saved(), Some(end), false),
            (TurnState::NotSaved, Some(CheckpointReason::Failed))
        );
    }
}

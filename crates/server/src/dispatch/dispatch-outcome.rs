use zenro_contract::adapter::TurnEndStatus;
use zenro_contract::event::RunEndStatus;

use crate::run::record::RunOutcome;

pub fn outcome_from_end(status: TurnEndStatus, error: Option<String>) -> RunOutcome {
    let status = match status {
        TurnEndStatus::Completed => RunEndStatus::Completed,
        TurnEndStatus::Failed => RunEndStatus::Failed,
        TurnEndStatus::Interrupted => RunEndStatus::Interrupted,
        TurnEndStatus::Unknown => {
            return RunOutcome::Unknown {
                reason: error.unwrap_or("adapter reported an unknown outcome".to_owned()),
            };
        }
    };

    RunOutcome::Ended { status, error }
}

pub fn closed_outcome(saw_anything: bool) -> RunOutcome {
    let reason = "adapter closed its events without Ended".to_owned();

    if saw_anything {
        return RunOutcome::Ended {
            status: RunEndStatus::Failed,
            error: Some(reason),
        };
    }

    RunOutcome::Unknown { reason }
}

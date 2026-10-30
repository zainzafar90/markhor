use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::RunId;
use markhor_contract::run_end::EndReason;

use crate::run::record::RunOutcome;

pub fn outcome_from_end(
    status: TurnEndStatus,
    error: Option<String>,
    reason: Option<EndReason>,
) -> RunOutcome {
    let status = match status {
        /* a classified failure never reads as Completed */
        TurnEndStatus::Completed if reason.is_some() => RunEndStatus::Failed,
        TurnEndStatus::Completed => RunEndStatus::Completed,
        TurnEndStatus::Failed => RunEndStatus::Failed,
        TurnEndStatus::Interrupted => RunEndStatus::Interrupted,
        TurnEndStatus::Unknown => {
            return RunOutcome::Unknown {
                reason: error.unwrap_or("adapter reported an unknown outcome".to_owned()),
            };
        }
    };

    RunOutcome::Ended {
        status,
        error,
        reason,
    }
}

pub fn ended(status: RunEndStatus, error: impl Into<String>) -> RunOutcome {
    RunOutcome::Ended {
        status,
        error: Some(error.into()),
        reason: None,
    }
}

pub fn closed_outcome(saw_anything: bool) -> RunOutcome {
    let reason = "adapter closed its events without Ended".to_owned();

    if saw_anything {
        return ended(RunEndStatus::Failed, reason);
    }

    RunOutcome::Unknown { reason }
}

/* fixed class only: error text can hold anything the agent said */
pub fn log_run_end(run_id: RunId, outcome: &RunOutcome) {
    match outcome {
        RunOutcome::Ended {
            status,
            error,
            reason,
        } => {
            tracing::info!(%run_id, ?status, ?reason, has_error = error.is_some(), "run ended");
        }
        RunOutcome::Unknown { .. } => tracing::info!(%run_id, "run ended with unknown outcome"),
    }
}

#[cfg(test)]
#[path = "dispatch-outcome-log-tests.rs"]
mod log_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_classified_end_never_reads_as_completed() {
        let outcome = outcome_from_end(
            TurnEndStatus::Completed,
            Some("Usage limit reached".to_owned()),
            Some(EndReason::UsageLimit),
        );

        assert_eq!(
            outcome,
            RunOutcome::Ended {
                status: RunEndStatus::Failed,
                error: Some("Usage limit reached".to_owned()),
                reason: Some(EndReason::UsageLimit),
            }
        );
    }
}

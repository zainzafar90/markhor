use zenro_contract::agent_cli::UpdateOutcome;

use crate::agent_cli::run::Ended;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finish {
    pub outcome: UpdateOutcome,
    pub to_version: Option<String>,
    pub exit_code: Option<i32>,
    pub last_line: Option<String>,
}

impl Finish {
    fn of(outcome: UpdateOutcome, last_line: Option<String>) -> Self {
        Self {
            outcome,
            to_version: None,
            exit_code: None,
            last_line,
        }
    }
}

/* only a clean exit earns a re-probe of the version */
pub fn needs_reprobe(run: &Result<Ended, String>) -> bool {
    matches!(run, Ok(Ended::Exited(Some(0))))
}

/* after: the version read again once the updater exited cleanly */
pub fn decide(
    run: Result<Ended, String>,
    from: Option<&str>,
    after: Option<Result<String, String>>,
    tail_last: Option<String>,
) -> Finish {
    match run {
        Err(error) => Finish::of(UpdateOutcome::Failed, Some(error)),
        Ok(Ended::TimedOut) => Finish::of(
            UpdateOutcome::Unknown,
            Some("Timed out; it may have finished. Refresh to check.".to_owned()),
        ),
        Ok(Ended::Exited(Some(0))) => decide_clean(from, after),
        Ok(Ended::Exited(code)) => Finish {
            exit_code: code,
            ..Finish::of(
                UpdateOutcome::Failed,
                Some(tail_last.unwrap_or_else(|| "It exited without a message.".to_owned())),
            )
        },
    }
}

fn decide_clean(from: Option<&str>, after: Option<Result<String, String>>) -> Finish {
    let clean = |outcome, to: String| Finish {
        to_version: Some(to),
        exit_code: Some(0),
        ..Finish::of(outcome, None)
    };

    match after {
        Some(Ok(to)) if from == Some(to.as_str()) => clean(UpdateOutcome::AlreadyLatest, to),
        Some(Ok(to)) => clean(UpdateOutcome::Updated, to),
        Some(Err(why)) => Finish {
            exit_code: Some(0),
            ..Finish::of(
                UpdateOutcome::Unknown,
                Some(format!(
                    "The updater finished, but the new version is unknown: {why}"
                )),
            )
        },
        None => Finish {
            exit_code: Some(0),
            ..Finish::of(
                UpdateOutcome::Unknown,
                Some("The updater finished; the version was not read again.".to_owned()),
            )
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(version: &str) -> Option<Result<String, String>> {
        Some(Ok(version.to_owned()))
    }

    #[test]
    fn a_clean_exit_with_a_new_version_is_updated() {
        let done = decide(Ok(Ended::Exited(Some(0))), Some("2.1.0"), ok("2.2.0"), None);

        assert_eq!(done.outcome, UpdateOutcome::Updated);
        assert_eq!(done.to_version.as_deref(), Some("2.2.0"));
    }

    #[test]
    fn a_clean_exit_with_the_same_version_is_already_latest() {
        let done = decide(Ok(Ended::Exited(Some(0))), Some("2.1.0"), ok("2.1.0"), None);

        assert_eq!(done.outcome, UpdateOutcome::AlreadyLatest);
    }

    #[test]
    fn a_clean_exit_with_an_unreadable_new_version_is_unknown_not_updated() {
        let after = Some(Err("printed no version".to_owned()));
        let done = decide(Ok(Ended::Exited(Some(0))), Some("2.1.0"), after, None);

        assert_eq!(done.outcome, UpdateOutcome::Unknown);
    }

    #[test]
    fn a_failing_exit_keeps_the_code_and_the_last_line() {
        let tail = Some("EACCES: permission denied".to_owned());
        let done = decide(Ok(Ended::Exited(Some(1))), Some("2.1.0"), None, tail);

        assert_eq!(done.outcome, UpdateOutcome::Failed);
        assert_eq!(done.exit_code, Some(1));
        assert_eq!(done.last_line.as_deref(), Some("EACCES: permission denied"));
    }

    #[test]
    fn a_timeout_is_unknown_because_the_updater_may_have_finished() {
        let done = decide(Ok(Ended::TimedOut), Some("2.1.0"), None, None);

        assert_eq!(done.outcome, UpdateOutcome::Unknown);
        assert!(done.last_line.unwrap().contains("Refresh"));
    }

    #[test]
    fn an_updater_that_cannot_start_is_failed_with_the_reason() {
        let done = decide(Err("cannot start x".to_owned()), None, None, None);

        assert_eq!(done.outcome, UpdateOutcome::Failed);
        assert_eq!(done.last_line.as_deref(), Some("cannot start x"));
    }

    #[test]
    fn only_a_zero_exit_is_read_again() {
        assert!(needs_reprobe(&Ok(Ended::Exited(Some(0)))));
        assert!(!needs_reprobe(&Ok(Ended::Exited(Some(1)))));
        assert!(!needs_reprobe(&Ok(Ended::TimedOut)));
    }
}

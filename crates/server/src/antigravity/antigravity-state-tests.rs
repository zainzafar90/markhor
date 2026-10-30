use super::*;

#[test]
fn a_job_runs_until_it_ends_and_a_new_one_clears_the_old_problem() {
    let mut state = State::new();

    assert_eq!(state.running(), None);

    state.begin(Kind::Install);

    assert_eq!(state.running(), Some(Kind::Install));

    state.end(Some(AntigravityProblem::DownloadFailed));

    assert_eq!(state.running(), None);
    assert_eq!(state.problem, Some(AntigravityProblem::DownloadFailed));

    state.begin(Kind::SignIn);

    assert_eq!(state.problem, None);
}

#[test]
fn cancel_signals_only_a_running_job() {
    let mut state = State::new();

    assert!(!state.cancel());

    let cancel = state.begin(Kind::SignIn);

    assert!(!*cancel.borrow());
    assert!(state.cancel());
    assert!(*cancel.borrow());
}

#[test]
fn a_remembered_check_is_dropped_when_a_job_starts_or_ends() {
    let mut state = State::new();

    state.remember(AuthState::SignedIn);

    assert_eq!(state.fresh_auth(), Some(AuthState::SignedIn));

    state.begin(Kind::Install);

    assert_eq!(state.fresh_auth(), None);

    state.remember(AuthState::SignedOut);
    state.end(None);

    assert_eq!(state.fresh_auth(), None);
}

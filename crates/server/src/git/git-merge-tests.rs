use markhor_contract::reply::ErrorCode;

use super::*;

#[test]
fn only_failing_or_pending_checks_ask_first() {
    assert!(checks_question(Some(ChecksSummary::Failing)).is_some());
    assert!(checks_question(Some(ChecksSummary::Pending)).is_some());
    assert!(checks_question(Some(ChecksSummary::Passing)).is_none());
    assert!(checks_question(Some(ChecksSummary::NoChecks)).is_none());
    assert!(checks_question(None).is_none());
}

#[test]
fn a_confirmed_merge_skips_the_question() {
    let asked = require_confirmed(false, "Sure?".to_owned());

    assert!(matches!(
        asked,
        Err(OpError::Rejected {
            code: ErrorCode::ConfirmRequired,
            ..
        })
    ));
    assert!(require_confirmed(true, "Sure?".to_owned()).is_ok());
}

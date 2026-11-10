use super::*;
use markhor_contract::reply::ErrorReply;

const ID: &str = "00000000-0000-4000-8000-000000000001";

fn reply(done: bool) -> GitActionReply {
    serde_json::from_value(serde_json::json!({
        "environment_id": ID,
        "conversation_id": ID,
        "action": "commit",
        "done": done,
        "branch": null,
        "commit": null,
        "pr_url": null,
        "pr_number": null,
    }))
    .unwrap()
}

fn rejected(code: &str) -> Failure {
    let error: ErrorReply = serde_json::from_value(serde_json::json!({
        "environment_id": null,
        "error": code,
        "message": "main is the default branch. Do this on main anyway?",
    }))
    .unwrap();

    Failure::Rejected {
        status: 409,
        error,
        retry_after_ms: None,
    }
}

#[test]
fn done_and_nothing_map_from_the_reply() {
    assert_eq!(outcome(Ok(reply(true))), Ok(GitOutcome::Done));
    assert_eq!(outcome(Ok(reply(false))), Ok(GitOutcome::Nothing));
}

#[test]
fn confirm_required_is_a_question_not_an_error() {
    let Ok(GitOutcome::NeedsConfirm { question }) = outcome(Err(rejected("confirm_required")))
    else {
        panic!("expected a question");
    };

    assert!(question.contains("default branch"));
}

#[test]
fn other_rejections_stay_errors() {
    assert!(outcome(Err(rejected("detached_head"))).is_err());
    assert!(outcome(Err(Failure::Unauthorized)).is_err());
}

#[test]
fn only_a_tap_sets_a_flag() {
    assert_eq!(flags(GitAnswer::Ask), (false, false));
    assert_eq!(flags(GitAnswer::Confirmed), (true, false));
    assert_eq!(flags(GitAnswer::BranchOff), (false, true));
}

use crate::pull_request::failure::failure;
use crate::pull_request::gitlab_approvals::{approvals_path, reviews_of, reviews_or_none};
use markhor_contract::pull_request_conversation::PrReviewVerdict;
use markhor_contract::pull_request_facts::PrFailureClass;

/* hand-written from GitLab's merge request approvals docs */
const APPROVALS: &str = r#"{
 "id":5,"iid":7,"state":"opened","approvals_required":2,"approvals_left":1,
 "approved_by":[
  {"user":{"id":50,"name":"Amy","username":"amy","state":"active"}},
  {"user":{"id":51,"name":"Bo","username":"bo","state":"active"}}]
}"#;

#[test]
fn approvers_become_approved_reviews() {
    let reviews = reviews_of(APPROVALS).unwrap();
    let who: Vec<&str> = reviews.iter().map(|r| r.author.as_str()).collect();

    assert_eq!(who, ["amy", "bo"]);
    assert_eq!(reviews[0].id, "approval-50");
    assert!(
        reviews
            .iter()
            .all(|r| r.verdict == PrReviewVerdict::Approved)
    );
}

#[test]
fn no_approvers_gives_no_reviews() {
    assert!(reviews_of(r#"{"approved_by":[]}"#).unwrap().is_empty());
    assert!(reviews_of("{}").unwrap().is_empty());
}

#[test]
fn unreadable_text_is_a_failure() {
    assert!(reviews_of("<html>").is_err());
}

#[test]
fn path_encodes_the_project() {
    assert_eq!(
        approvals_path("g/sub/app", 7),
        "projects/g%2Fsub%2Fapp/merge_requests/7/approvals"
    );
}

#[test]
fn a_missing_endpoint_gives_no_reviews() {
    assert!(
        reviews_or_none(Err(failure(PrFailureClass::PrNotFound)))
            .unwrap()
            .is_empty()
    );
    assert_eq!(reviews_or_none(Ok(APPROVALS.to_owned())).unwrap().len(), 2);
}

#[test]
fn other_approval_failures_propagate() {
    for class in [
        PrFailureClass::GhUnreachable,
        PrFailureClass::GhRateLimited,
        PrFailureClass::GhTimeout,
        PrFailureClass::GhLoggedOut,
    ] {
        assert_eq!(
            reviews_or_none(Err(failure(class))).unwrap_err().class,
            class
        );
    }

    assert!(reviews_or_none(Ok("<html>".to_owned())).is_err());
}

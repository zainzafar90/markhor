use super::*;

#[test]
fn a_reason_is_a_fixed_label_by_end_reason_or_error_class() {
    let failed = RunEndStatus::Failed;

    assert_eq!(
        reason_label(failed, None, Some("rate_limit")),
        Some("Rate limited")
    );

    assert_eq!(
        reason_label(failed, None, Some("signed_out")),
        Some("Signed out")
    );

    assert_eq!(
        reason_label(failed, Some("request timed out"), None),
        Some("Timed out")
    );

    assert_eq!(
        reason_label(failed, Some("agent exited with code 1"), None),
        Some("Agent exited")
    );

    assert_eq!(
        reason_label(failed, Some("boom"), None),
        Some("Agent error")
    );

    assert_eq!(reason_label(failed, None, None), Some("Agent error"));

    assert_eq!(
        reason_label(RunEndStatus::Interrupted, None, None),
        Some("Stopped")
    );

    assert_eq!(
        reason_label(RunEndStatus::Completed, Some("noise"), None),
        None
    );
}

#[test]
fn error_text_with_secrets_never_appears() {
    let error = "password=hunter2 token abc https://u:pw@host Authorization: Bearer xyz";
    let label = reason_label(RunEndStatus::Failed, Some(error), None).unwrap_or_default();

    for secret in ["hunter2", "abc", "pw", "xyz", "Bearer"] {
        assert!(!label.contains(secret), "{label}");
    }
}

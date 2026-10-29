use super::*;

#[test]
fn a_long_reason_is_cut_to_the_cap() {
    let reason = short_reason(Some("x".repeat(500)), None).unwrap_or_default();

    assert_eq!(reason.chars().count(), REASON_MAX_CHARS);
}

#[test]
fn a_blank_error_falls_back_to_the_end_reason() {
    let reason = short_reason(Some("  ".to_owned()), Some("rate_limit".to_owned()));

    assert_eq!(reason.as_deref(), Some("rate_limit"));
    assert_eq!(short_reason(None, None), None);
}

#[test]
fn credentials_in_the_error_are_redacted() {
    let reason = short_reason(
        Some("push to https://me:hunter2@host/r failed".to_owned()),
        None,
    )
    .unwrap_or_default();

    assert!(!reason.contains("hunter2"), "{reason}");
}

#[test]
fn a_question_summary_is_its_first_question() {
    let raw = r#"[{"id":"q1","header":"h","question":"Which runner?","options":[],"multi_select":false,"allow_other":true}]"#;

    assert_eq!(question_summary(raw).unwrap_or_default(), "Which runner?");
    assert_eq!(question_summary("[]").unwrap_or_default(), NO_QUESTION_TEXT);
}

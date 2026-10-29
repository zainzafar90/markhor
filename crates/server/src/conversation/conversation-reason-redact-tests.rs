use super::*;

fn hides(text: &str, secret: &str) {
    let shown = short_reason(text);

    assert!(!shown.contains(secret), "{text} -> {shown}");
}

#[test]
fn key_value_secrets_are_hidden() {
    hides("login failed password=hunter2 for me", "hunter2");
    hides("env API_KEY=abc123xyz set", "abc123xyz");
    hides("sent access_token:abcdef now", "abcdef");
    hides("curl --password hunter2 host", "hunter2");
    hides("Authorization: Bearer abc.def.ghi", "abc.def.ghi");
    hides(r#"{"token":"abc123"} rejected"#, "abc123");
    hides(r#""secret": "s3cr3t" rejected"#, "s3cr3t");
}

#[test]
fn shared_redaction_runs_too() {
    hides("push https://me:hunter2@host/r failed", "hunter2");
}

#[test]
fn plain_failures_stay_readable() {
    assert_eq!(short_reason("2 of 48 tests failed"), "2 of 48 tests failed");
    assert_eq!(
        short_reason("see https://host:8080/x"),
        "see https://host:8080/x"
    );
}

#[test]
fn the_cut_comes_after_redaction() {
    let long = format!("{} password=hunter2", "x".repeat(190));
    let shown = short_reason(&long);

    assert_eq!(shown.chars().count(), REASON_MAX_CHARS);
    assert!(!shown.contains("hunter"), "{shown}");
}

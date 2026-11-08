use super::*;

fn hides(raw: &str, secret: &str, expected: Option<&str>) {
    let shown = without_secrets(raw);

    assert!(!shown.contains(secret), "{secret} shown in {shown:?}");
    assert!(shown.contains(HIDDEN), "{shown}");

    if let Some(expected) = expected {
        assert_eq!(shown, expected);
    }
}

#[test]
fn a_credential_inside_a_json_string_is_hidden_and_text_around_it_stays() {
    hides(
        r#"{"response":"{\"password\":\"hunter2\"}"}"#,
        "hunter2",
        Some(r#"{"response":"{\"password\":\"[hidden]\"}"}"#),
    );
}

#[test]
fn a_credential_is_hidden_at_every_escape_depth() {
    let mut wrapped = serde_json::json!({"password": "hunter2", "user": "zain"}).to_string();

    for depth in 1..=4 {
        wrapped = serde_json::json!({ "response": wrapped }).to_string();
        let shown = without_secrets(&wrapped);

        assert!(!shown.contains("hunter2"), "depth {depth}: {shown}");
        assert!(shown.contains("zain"), "depth {depth}: {shown}");
        assert!(shown.contains(HIDDEN), "depth {depth}: {shown}");
    }
}

#[test]
fn an_unquoted_nested_credential_is_hidden() {
    hides(r#"{"response":"{\"password\":123456}"}"#, "123456", None);
    hides(
        r#"{"response":"{\"api_key\": \"k-1-2\", \"id\": 7}"}"#,
        "k-1-2",
        None,
    );
}

#[test]
fn nested_fields_that_are_not_credentials_stay_readable() {
    let raw = r#"{"response":"{\"user\":\"zain\",\"max_tokens\":9}"}"#;

    assert_eq!(without_secrets(raw), raw);
}

#[test]
fn an_escaped_quote_inside_a_credential_does_not_end_it() {
    hides(
        r#"password="abc\"def" next"#,
        "def",
        Some(r#"password="[hidden]" next"#),
    );
    hides(
        r#"{"password":"ab\"cd","user":"zain"}"#,
        "cd",
        Some(r#"{"password":"[hidden]","user":"zain"}"#),
    );
    hides(
        r#"login --password "abc\"def" now"#,
        "def",
        Some("login --password [hidden] now"),
    );
    hides(r#"login --password "abc\"def"#, "def", None);
}

#[test]
fn a_flag_with_an_unclosed_quote_does_not_hide_a_later_credential_flag() {
    hides(
        r#"--note "prefix --password hunter2"#,
        "hunter2",
        Some(r#"--note "prefix --password [hidden]"#),
    );
}

#[test]
fn an_escaped_space_stays_inside_a_flags_value() {
    hides(
        r"--password alpha\ bravo tail",
        "bravo",
        Some("--password [hidden] tail"),
    );
}

#[test]
fn adjacent_quoted_fragments_are_one_value() {
    hides(
        r#"login --password "a""b" now"#,
        "b",
        Some("login --password [hidden] now"),
    );
}

#[test]
fn a_credential_container_is_hidden_whole() {
    hides(r#"{"passwords":["hunter2","other"]}"#, "hunter2", None);
    hides(r#"{"credentials":{"user":"hunter2"}}"#, "hunter2", None);
    hides(
        r#"{"out":"{\"passwords\":[\"hunter2\"]}"}"#,
        "hunter2",
        None,
    );
}

#[test]
fn nested_brackets_do_not_end_a_container_early() {
    hides(
        r#"{"credentials":{"a":["x"],"b":"hunter2"},"id":7}"#,
        "hunter2",
        Some(r#"{"credentials":[hidden],"id":7}"#),
    );
    hides(
        r#"{"secrets":["]","hunter2"],"id":7}"#,
        "hunter2",
        Some(r#"{"secrets":[hidden],"id":7}"#),
    );
}

#[test]
fn a_container_over_several_lines_is_hidden_whole() {
    hides(
        "\"credentials\": {\n  \"user\": \"zain\",\n  \"pass\": \"hunter2\"\n}\nafter",
        "hunter2",
        Some("\"credentials\": [hidden]\nafter"),
    );
}

#[test]
fn an_unclosed_container_hides_to_the_end() {
    hides(r#"{"secrets":["hunter2","other"#, "other", None);
}

use super::*;

fn hides(raw: &str, secret: &str, expected: Option<&str>) {
    let shown = without_secrets(raw);

    assert!(!shown.contains(secret), "{secret} shown in {shown}");
    assert!(shown.contains(HIDDEN), "{shown}");

    if let Some(expected) = expected {
        assert_eq!(shown, expected);
    }
}

#[test]
fn bearer_tokens_are_hidden() {
    hides(
        "request failed: Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2lnbmF0dXJl",
        "eyJhbGciOiJIUzI1NiJ9",
        Some("request failed: Bearer [hidden]"),
    );
}

#[test]
fn url_query_fragment_and_userinfo_are_hidden_but_host_and_path_stay() {
    hides(
        "GET https://api.example.com/v1/runs?token=abc123&page=2 failed (401).",
        "abc123",
        Some("GET https://api.example.com/v1/runs?[hidden] failed (401)."),
    );
    hides(
        "open http://127.0.0.1:7420/#pair=9f8e7d6c5b4a",
        "9f8e7d6c5b4a",
        None,
    );
    hides(
        "unable to access 'https://zain:ghp_secretvalue@github.com/z/markhor.git/'",
        "ghp_secretvalue",
        Some("unable to access 'https://[hidden]@github.com/z/markhor.git/'"),
    );
}

#[test]
fn values_of_secret_named_keys_are_hidden() {
    hides(
        "password=hunter2 rejected",
        "hunter2",
        Some("password=[hidden] rejected"),
    );
    hides(
        r#"{"api_key":"abc-def"}"#,
        "abc-def",
        Some(r#"{"api_key":"[hidden]"}"#),
    );
    hides("Authorization: Basic dXNlcjpwYXNz", "dXNlcjpwYXNz", None);
}

#[test]
fn counts_of_tokens_are_not_credentials() {
    for text in ["max_tokens: 4096", "tokenCount=12", "usage_tokens=9"] {
        assert_eq!(without_secrets(text), text);
    }
}

#[test]
fn well_known_key_shapes_are_hidden_anywhere() {
    hides(
        "failed with sk-ant-api03-abcdefghijklmnop1234",
        "abcdefghijklmnop",
        None,
    );
    hides(
        "env ghp_16C7e42F292c6912E7710c838347Ae178B4a leaked",
        "16C7e42F",
        None,
    );
}

#[test]
fn a_markhor_device_token_is_hidden() {
    let token = format!("markhor_{}_{}", "a1".repeat(6), "b2".repeat(32));

    hides(&format!("paired with {token} ok"), &token, None);
}

#[test]
fn plain_text_is_untouched() {
    for text in [
        "Could not reach the server. Try again.",
        "HTTP 503 without a contract error body",
        "no such route",
    ] {
        assert_eq!(without_secrets(text), text);
    }
}

#[test]
fn whitespace_around_the_separator_does_not_hide_a_secret() {
    for raw in [
        "{\"password\" : \"puddles\"}",
        "password\t=\tpuddles",
        "{\"password\"\n:\n\"puddles\"}",
        "token =\r\n puddles",
        "api_key\n= puddles",
    ] {
        hides(raw, "puddles", None);
    }
}

#[test]
fn a_header_value_does_not_swallow_the_next_line() {
    let shown = without_secrets("Authorization: \nContent-Type: text/plain");

    assert!(shown.contains("Content-Type: text/plain"), "{shown}");
}

#[test]
fn a_quoted_secret_with_spaces_is_fully_masked() {
    for (raw, tail) in [
        ("password=\"hunter two three\" next", "next"),
        ("{\"token\": \"abc def ghi\", \"ok\": 1}", "\"ok\": 1"),
        ("api_key = 'one two' tail", "tail"),
    ] {
        let shown = without_secrets(raw);

        for word in ["two", "three", "def", "ghi", "one"] {
            assert!(
                !shown
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == word),
                "{word} shown in {shown}"
            );
        }

        assert!(shown.contains(tail), "{shown}");
    }
}

#[test]
fn a_space_separated_credential_flag_is_hidden() {
    hides(
        "markhor pair --token 3f9a1c7e5b2d4a60",
        "3f9a1c7e5b2d4a60",
        Some("markhor pair --token [hidden]"),
    );
    hides(
        "login --password hunter2 now",
        "hunter2",
        Some("login --password [hidden] now"),
    );
    hides(
        "login --password \"two words\" now",
        "two words",
        Some("login --password [hidden] now"),
    );
    hides("login --password 'two words'", "two words", None);
    hides("login --password \"cut off by a clip", "cut off", None);
    hides("run --api-key=abc123xyz", "abc123xyz", None);
}

#[test]
fn adjacent_quoted_fragments_are_one_value() {
    hides(
        "login --password \"a\"\"bsecret\" now",
        "bsecret",
        Some("login --password [hidden] now"),
    );
    hides("login --password \"a\"bare now", "bare", None);
    hides("login --password bare\"quoted\" now", "quoted", None);
}

#[test]
fn other_flags_stay_readable() {
    for line in [
        "run --max-tokens 100 --verbose",
        "git commit --author zain",
        "login --password --verbose",
        "cut a--token value",
        "login --password",
    ] {
        assert_eq!(without_secrets(line), line);
    }
}

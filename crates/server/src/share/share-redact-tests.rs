use super::*;

const HOME: &str = "/Users/zain";

#[test]
fn seeded_keys_tokens_and_bearer_headers_are_hidden_and_counted() {
    let text = "key sk-ant-api03-abcdefghijklmnopqrstuvwx and ghp_abcDEF1234567890xyz\n\
                Authorization: Bearer abc.def.ghi\n";
    let found = redact_text(text, HOME);

    assert_eq!(
        found.text,
        "key [redacted] and [redacted]\nAuthorization: [redacted] [redacted]\n"
    );
    assert_eq!(found.hidden, 4);
}

#[test]
fn a_name_value_pair_hides_only_the_value() {
    let found = redact_text("export API_TOKEN=abc123 then run", HOME);

    assert_eq!(found.text, "export API_TOKEN=[redacted] then run");
    assert_eq!(found.hidden, 1);
}

#[test]
fn prose_that_mentions_a_key_or_token_is_left_alone() {
    let text = "the cache key must be unique, and a token limit applies";
    let found = redact_text(text, HOME);

    assert_eq!(found.text, text);
    assert_eq!(found.hidden, 0);
}

#[test]
fn the_home_path_becomes_a_tilde_only_at_a_path_boundary() {
    let found = redact_text(
        "see /Users/zain/projects/app and /Users/zainab/x and /Users/zain",
        HOME,
    );

    assert_eq!(found.text, "see ~/projects/app and /Users/zainab/x and ~");
    assert_eq!(found.hidden, 0);
}

#[test]
fn credentials_inside_a_url_are_dropped_and_counted() {
    let found = redact_text("clone https://zain:pw1234@github.com/z/r.git now", HOME);

    assert_eq!(found.text, "clone https://github.com/z/r.git now");
    assert_eq!(found.hidden, 1);
}

#[test]
fn line_breaks_and_blank_lines_survive() {
    let found = redact_text("a\n\n  b\r\nc", HOME);

    assert_eq!(found.text, "a\n\n  b\r\nc");
}

#[test]
fn an_empty_home_changes_no_path() {
    assert_eq!(redact_text("/Users/zain/x", "").text, "/Users/zain/x");
}

/* S55: the bench runs this in release and reads the line */
#[test]
#[ignore = "timing; run in release by the bench"]
fn redacting_one_mebibyte_prints_its_time() {
    let line = "run `cargo test` with api_key=sk-ant-abcdefghijklmnop at /Users/zain/app\n";
    let text = line.repeat((1 << 20) / line.len());
    let started = std::time::Instant::now();
    let found = redact_text(&text, HOME);

    println!(
        "SHARE_REDACT_MS {:.1}",
        started.elapsed().as_secs_f64() * 1_000.0
    );

    assert!(found.hidden > 0);
}

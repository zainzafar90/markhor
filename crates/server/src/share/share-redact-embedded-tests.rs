use super::hide_embedded;
use crate::share::redact::redact_text;

const KEY: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwx";

#[test]
fn a_key_inside_markdown_or_punctuation_is_hidden() {
    for wrapped in [
        format!("`{KEY}`"),
        format!("**{KEY}**"),
        format!("[key]({KEY})"),
        format!("<{KEY}>"),
        format!("key={KEY}."),
        format!("- {KEY}"),
    ] {
        let found = redact_text(&format!("use {wrapped} now"), "/Users/zain");

        assert!(
            !found.text.contains("sk-ant"),
            "{wrapped} -> {}",
            found.text
        );
        assert!(found.hidden >= 1, "{wrapped}");
    }
}

#[test]
fn a_minted_device_token_inside_markdown_is_hidden() {
    let token = crate::access::device_token::new_device_token()
        .map(|minted| minted.token)
        .unwrap_or_default();

    assert!(token.starts_with("markhor_"));

    for wrapped in [format!("`{token}`"), format!("**{token}**"), token.clone()] {
        let found = redact_text(&format!("use {wrapped} now"), "/Users/zain");

        assert!(
            !found.text.contains(&token[8..]),
            "{wrapped} -> {}",
            found.text
        );
        assert!(found.hidden >= 1, "{wrapped}");
    }
}

#[test]
fn a_token_in_a_url_query_or_fragment_is_hidden_and_the_rest_kept() {
    for (url, kept) in [
        ("https://app.test/cb#token=abc123&state=1", "state=1"),
        ("https://api.test/v1?access_token=abc123&page=2", "page=2"),
        ("(https://api.test/v1?page=2&api_key=abc123)", "page=2"),
    ] {
        let found = redact_text(&format!("open {url} please"), "/Users/zain");

        assert!(!found.text.contains("abc123"), "{url} -> {}", found.text);
        assert!(found.text.contains(kept), "{url} -> {}", found.text);
        assert_eq!(found.hidden, 1, "{url}");
    }
}

#[test]
fn ordinary_links_words_and_look_alikes_are_untouched() {
    for text in [
        "see https://example.com/docs?page=2&sort=asc#section",
        "ask-me-about-risk-based-testing and task-force-1234567890",
        "https://example.com/signup?design=1",
        "the sk- prefix alone",
    ] {
        assert_eq!(hide_embedded(text), (text.to_owned(), 0), "{text}");
    }
}

#[test]
fn text_with_multibyte_characters_around_a_key_survives() {
    let found = hide_embedded(&format!("clé « {KEY} » fin"));

    assert_eq!(found, ("clé « [redacted] » fin".to_owned(), 1));
}

#[test]
fn a_whole_value_goes_even_with_markdown_characters_inside_or_an_encoded_name() {
    for url in [
        "https://service.example/?token=*visible123",
        "https://service.example/?token=a*b*visible123",
        "https://service.example/?%74oken=visible123",
        "https://service.example/?api%5Fkey=visible123",
        "https://service.example/?token%3Dvisible123",
        "https://service.example/#access_token=visible123&token_type=bearer",
        "[link](https://service.example/?token=visible123)",
    ] {
        let found = redact_text(&format!("open {url} now"), "/Users/zain");

        assert!(
            !found.text.contains("visible123"),
            "{url} -> {}",
            found.text
        );
    }

    let linked = redact_text("(https://a.test/?token=abc123)", "/Users/zain");

    assert_eq!(linked.text, "(https://a.test/?token=[redacted])");
}

#[test]
fn a_very_long_line_is_redacted_in_linear_time() {
    let shapes = [
        "a".repeat(200_000),
        "sk-".repeat(70_000),
        "ghp_".repeat(50_000),
        "https://".repeat(25_000),
        format!("https://x.test/{}", "?token=a&".repeat(22_000)),
        "%".repeat(200_000),
        "token=a ".repeat(25_000),
        format!("sk-{}", "-".repeat(200_000)),
    ];

    for line in shapes {
        let started = std::time::Instant::now();
        let found = redact_text(&line, "/Users/zain");

        assert!(
            started.elapsed() < std::time::Duration::from_secs(3),
            "{:?} took {:?}",
            &line[..12],
            started.elapsed()
        );
        assert!(found.text.len() <= line.len() + 2_000_000);
    }
}

#[test]
fn many_short_tokens_are_replaced_in_one_pass() {
    let line = format!("x,{}", "ghp_,".repeat(160_000));
    let started = std::time::Instant::now();
    let found = redact_text(&line, "/Users/zain");

    assert!(
        found.text.starts_with("x,***,***,"),
        "{}",
        &found.text[..20]
    );
    assert!(
        started.elapsed() < std::time::Duration::from_millis(500),
        "took {:?}",
        started.elapsed()
    );
}

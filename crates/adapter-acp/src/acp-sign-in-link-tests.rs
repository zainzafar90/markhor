use super::*;

const GOOD: &str = "https://accounts.google.com/o/oauth2/v2/auth?client_id=abc&response_type=code\
&redirect_uri=http%3A%2F%2F127.0.0.1%3A51234%2F&state=s-1&scope=openid+email";

#[test]
fn google_consent_url_with_a_loopback_return_is_read() {
    let link = parse_authorization_url(GOOD).unwrap();

    assert_eq!(link.redirect_uri, "http://127.0.0.1:51234/");
    assert_eq!(link.state, "s-1");
    assert_eq!(link.authorization_url, GOOD);
}

#[test]
fn the_agy_stdout_line_carries_a_link_but_a_foreign_url_does_not() {
    let line = format!("{STDOUT_PREFIX}{GOOD}\n");
    let foreign = format!("{STDOUT_PREFIX}https://evil.example/o/oauth2/v2/auth?state=a\n");

    assert!(link_in_stdout_line(&line).is_some());
    assert!(link_in_stdout_line(&foreign).is_none());
    assert!(link_in_stdout_line(GOOD).is_none());
}

#[test]
fn only_the_helper_line_carries_a_link() {
    let line = format!("{LINK_MARKER}{GOOD}\n");

    assert!(link_in_line(&line).is_some());
    assert!(link_in_line(GOOD).is_none());
    assert!(link_in_line("some log line").is_none());
}

#[test]
fn anything_else_is_refused() {
    let swap = |from: &str, to: &str| GOOD.replace(from, to);
    let refused = [
        swap("accounts.google.com", "evil.example"),
        swap("https://", "http://"),
        swap("v2/auth", "v2/token"),
        swap("accounts.google.com/", "user@accounts.google.com/"),
        swap("%2F127.0.0.1%3A51234%2F", "%2Flocalhost%3A51234%2F"),
        swap("%3A51234", "%3A80"),
        swap("%3A51234", "%3A051234"),
        swap("%3A51234", "%3A99999"),
        swap("%3A51234%2F", "%3A51234%2Fx"),
        swap("response_type=code", "response_type=token"),
        swap("state=s-1", "state="),
        format!("{GOOD}&state=other"),
        format!("{GOOD}#frag"),
        format!("{GOOD} x"),
        "not a url".to_owned(),
    ];

    for text in refused {
        assert!(parse_authorization_url(&text).is_none(), "{text}");
    }
}

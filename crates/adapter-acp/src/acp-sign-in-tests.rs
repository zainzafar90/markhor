use super::*;

fn method(id: &str, terminal: bool) -> AuthMethod {
    AuthMethod {
        terminal_env: Ok(Vec::new()),
        id: id.to_owned(),
        name: id.to_owned(),
        terminal_args: terminal.then(Vec::new),
    }
}

#[test]
fn only_a_browser_free_google_method_is_picked() {
    let methods = [
        method("gemini-api-key", false),
        method(GOOGLE_METHOD, false),
    ];

    assert_eq!(
        google_method(&methods).map(|m| m.id.as_str()),
        Some(GOOGLE_METHOD)
    );
}

#[test]
fn a_terminal_google_method_or_none_gives_nothing() {
    assert!(google_method(&[method(GOOGLE_METHOD, true)]).is_none());
    assert!(google_method(&[method("agent-platform", false)]).is_none());
    assert!(google_method(&[]).is_none());
}

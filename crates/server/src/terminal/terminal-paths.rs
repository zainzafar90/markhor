/* the path inside /v1, whether or not the router stripped it */
fn inside_v1(path: &str) -> &str {
    path.strip_prefix("/v1").unwrap_or(path)
}

/* keystrokes have their own limit, not the shared 120 a minute */
pub fn is_terminal_input(path: &str) -> bool {
    let rest = inside_v1(path).strip_prefix("/terminals/");

    rest.is_some_and(|rest| rest.ends_with("/input") && rest.matches('/').count() == 1)
}

/* streams under these paths end when the terminal switch goes off */
pub fn is_terminal_path(path: &str) -> bool {
    let path = inside_v1(path);

    path.starts_with("/terminals/") || path.starts_with("/terminal/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_terminals_input_route_skips_the_shared_limit() {
        assert!(is_terminal_input("/v1/terminals/abc/input"));
        assert!(is_terminal_input("/terminals/abc/input"));
        assert!(!is_terminal_input("/v1/terminals/abc/resize"));
        assert!(!is_terminal_input("/v1/terminals/abc/close"));
        assert!(!is_terminal_input("/v1/conversations/abc/input"));
        assert!(!is_terminal_input("/v1/terminals/a/b/input"));
        assert!(!is_terminal_input("/v1/terminals//input/x"));
    }

    #[test]
    fn terminal_paths_are_told_from_other_streams() {
        assert!(is_terminal_path("/v1/terminals/abc/output"));
        assert!(is_terminal_path("/terminal/access"));
        assert!(!is_terminal_path("/v1/events"));
        assert!(!is_terminal_path("/v1/conversations/abc/terminals"));
    }
}

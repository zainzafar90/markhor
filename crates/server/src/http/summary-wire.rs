use axum::http::HeaderMap;

use crate::http::worktree_wire::accepts_either;

/* only clients naming this read the outcome fields */
pub fn reads_outcome(headers: &HeaderMap) -> bool {
    accepts_either(headers, "markhor-summary=1", "zenro-summary=1")
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn only_an_explicit_accept_parameter_opts_in() {
        let mut headers = HeaderMap::new();

        assert!(!reads_outcome(&headers));
        headers.insert(
            "accept",
            HeaderValue::from_static("application/json; markhor-worktrees=1"),
        );
        assert!(!reads_outcome(&headers));
        headers.insert(
            "accept",
            HeaderValue::from_static("application/json; markhor-worktrees=1; markhor-summary=1"),
        );
        assert!(reads_outcome(&headers));
        headers.insert(
            "accept",
            HeaderValue::from_static("application/json; zenro-summary=1"),
        );
        assert!(reads_outcome(&headers));
    }
}

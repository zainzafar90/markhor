use zenro_contract::pull_request_facts::{PrFailure, PrFailureClass};
use zenro_contract::reply::ErrorCode;

const RATE_LIMITED: &[&str] = &["rate limit", "http 429", "too many requests"];
const NOT_FOUND: &[&str] = &[
    "could not resolve to a pullrequest",
    "no pull requests found",
    "http 404",
];
const LOGGED_OUT: &[&str] = &[
    "gh auth login",
    "not logged in",
    "http 401",
    "bad credentials",
];

pub fn classify(stderr: &str) -> PrFailureClass {
    let text = stderr.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| text.contains(needle));

    if has(RATE_LIMITED) {
        return PrFailureClass::GhRateLimited;
    }

    if has(NOT_FOUND) {
        return PrFailureClass::PrNotFound;
    }

    if has(LOGGED_OUT) {
        return PrFailureClass::GhLoggedOut;
    }

    PrFailureClass::GhUnreachable
}

pub fn error_code(class: PrFailureClass) -> ErrorCode {
    match class {
        PrFailureClass::GhMissing => ErrorCode::GhMissing,
        PrFailureClass::GhLoggedOut => ErrorCode::GhLoggedOut,
        PrFailureClass::GhRateLimited => ErrorCode::GhRateLimited,
        PrFailureClass::PrNotFound => ErrorCode::PrNotFound,
        PrFailureClass::GhUnreachable => ErrorCode::GitFailed,
        PrFailureClass::GhTimeout => ErrorCode::GhTimeout,
    }
}

pub fn failure(class: PrFailureClass) -> PrFailure {
    PrFailure {
        class,
        reset_at: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limit_wording_is_rate_limited_even_behind_a_403() {
        for text in [
            "GraphQL: API rate limit exceeded for user ID 1. (HTTP 403)",
            "HTTP 403: You have exceeded a secondary rate limit",
            "gh: HTTP 429: Too Many Requests",
        ] {
            assert_eq!(classify(text), PrFailureClass::GhRateLimited, "{text}");
        }
    }

    #[test]
    fn a_missing_pull_request_is_not_found() {
        for text in [
            "GraphQL: Could not resolve to a PullRequest with the number of 99. (repository.pullRequest)",
            "no pull requests found for branch \"x\"",
            "gh: Not Found (HTTP 404)",
        ] {
            assert_eq!(classify(text), PrFailureClass::PrNotFound, "{text}");
        }
    }

    #[test]
    fn a_signed_out_gh_is_logged_out() {
        for text in [
            "To get started with GitHub CLI, please run:  gh auth login",
            "You are not logged into any GitHub hosts",
            "gh: Bad credentials (HTTP 401)",
        ] {
            assert_eq!(classify(text), PrFailureClass::GhLoggedOut, "{text}");
        }
    }

    #[test]
    fn anything_else_is_unreachable_never_a_guess_at_a_better_class() {
        assert_eq!(
            classify("error connecting to api.github.com"),
            PrFailureClass::GhUnreachable
        );
        assert_eq!(classify(""), PrFailureClass::GhUnreachable);
    }

    #[test]
    fn each_class_maps_to_its_error_code() {
        assert_eq!(
            error_code(PrFailureClass::GhRateLimited),
            ErrorCode::GhRateLimited
        );
        assert_eq!(
            error_code(PrFailureClass::PrNotFound),
            ErrorCode::PrNotFound
        );
        assert_eq!(error_code(PrFailureClass::GhTimeout), ErrorCode::GhTimeout);
        assert_eq!(error_code(PrFailureClass::GhMissing), ErrorCode::GhMissing);
        assert_eq!(
            error_code(PrFailureClass::GhLoggedOut),
            ErrorCode::GhLoggedOut
        );
        assert_eq!(
            error_code(PrFailureClass::GhUnreachable),
            ErrorCode::GitFailed
        );
    }
}

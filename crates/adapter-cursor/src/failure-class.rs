use markhor_contract::run_end::EndReason;

const CONTEXT_FULL: [&str; 5] = [
    "context length",
    "context window",
    "prompt is too long",
    "maximum context",
    "too many tokens",
];
const USAGE_LIMIT: [&str; 5] = [
    "usage limit",
    "quota",
    "billing",
    "spend limit",
    "out of credits",
];
const RATE_LIMIT: [&str; 3] = ["rate limit", "rate_limit", "too many requests"];
const OVERLOADED: [&str; 2] = ["overloaded", "at capacity"];
const SIGNED_OUT: [&str; 6] = [
    "authentication required",
    "not logged in",
    "cursor-agent login",
    "agent login",
    "unauthorized",
    "invalid api key",
];

/* the CLI relays text; read its words */
pub fn classify(error: &str) -> Option<EndReason> {
    let text = error.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| text.contains(word));
    let code = |wanted: &str| {
        text.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word == wanted)
    };

    if says(&SIGNED_OUT) || code("401") {
        return Some(EndReason::SignedOut);
    }

    if says(&CONTEXT_FULL) {
        return Some(EndReason::ContextFull);
    }

    if says(&USAGE_LIMIT) {
        return Some(EndReason::UsageLimit);
    }

    if says(&RATE_LIMIT) || code("429") {
        return Some(EndReason::RateLimit);
    }

    if says(&OVERLOADED) || code("529") {
        return Some(EndReason::Overloaded);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cli_wording_maps_to_its_class() {
        let cases = [
            (
                "Authentication required to use Cursor Agent. Please run 'cursor-agent login' to authenticate.",
                EndReason::SignedOut,
            ),
            ("prompt is too long: 210000 tokens", EndReason::ContextFull),
            ("You hit your usage limit", EndReason::UsageLimit),
            ("HTTP 429", EndReason::RateLimit),
            ("529 overloaded", EndReason::Overloaded),
        ];

        for (error, reason) in cases {
            assert_eq!(classify(error), Some(reason), "{error}");
        }
    }

    #[test]
    fn plain_errors_and_digits_inside_words_stay_unclassified() {
        assert_eq!(classify("read 14290 bytes then failed"), None);
        assert_eq!(classify("Error: No prompt provided for print mode"), None);
    }
}

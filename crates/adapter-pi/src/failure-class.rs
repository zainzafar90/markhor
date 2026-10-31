use markhor_contract::run_end::EndReason;

const CONTEXT_FULL: [&str; 6] = [
    "context length",
    "context window",
    "context_length_exceeded",
    "prompt is too long",
    "maximum context",
    "too many tokens",
];
const USAGE_LIMIT: [&str; 5] = [
    "usage limit",
    "quota",
    "billing",
    "credit balance",
    "insufficient_quota",
];
const RATE_LIMIT: [&str; 3] = ["rate limit", "rate_limit", "too many requests"];
const OVERLOADED: [&str; 2] = ["overloaded", "overloaded_error"];
const SIGNED_OUT: [&str; 6] = [
    "no api key",
    "api key",
    "unauthorized",
    "authentication",
    "not logged in",
    "invalid x-api-key",
];

/* pi relays provider text; read its words */
pub fn classify(error: &str) -> Option<EndReason> {
    let text = error.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| text.contains(word));

    let code = |wanted: &str| {
        text.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word == wanted)
    };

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

    if says(&SIGNED_OUT) || code("401") {
        return Some(EndReason::SignedOut);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_wording_maps_to_its_class() {
        let cases = [
            (
                "400 prompt is too long: 210000 tokens",
                EndReason::ContextFull,
            ),
            ("You exceeded your current quota", EndReason::UsageLimit),
            ("429 rate_limit_error", EndReason::RateLimit),
            ("HTTP 429", EndReason::RateLimit),
            ("529 overloaded", EndReason::Overloaded),
            ("No API key for anthropic", EndReason::SignedOut),
            ("401 invalid credentials", EndReason::SignedOut),
        ];

        for (error, reason) in cases {
            assert_eq!(classify(error), Some(reason), "{error}");
        }
    }

    #[test]
    fn numbers_inside_other_words_and_plain_errors_stay_unclassified() {
        assert_eq!(classify("read 14290 bytes then failed"), None);
        assert_eq!(classify("pi could not finish this turn"), None);
    }
}

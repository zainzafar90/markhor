use markhor_contract::run_end::EndReason;
use serde_json::Value;

use crate::payload::error_text;

const CONTEXT_WORDS: [&str; 4] = [
    "context window",
    "context length",
    "prompt is too long",
    "maximum context",
];

/* Session.StructuredError: {type, message, status?} */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub text: Option<String>,
    pub reason: Option<EndReason>,
}

impl Failure {
    pub fn of(error: &Value) -> Self {
        Self {
            text: error_text(error),
            reason: classify(error),
        }
    }

    pub fn text(text: String) -> Self {
        Self {
            text: Some(text),
            reason: None,
        }
    }

    /* plain wording first, the provider's words after */
    pub fn message(&self) -> String {
        let provider = self.text.as_deref().unwrap_or_default();
        let Some(plain) = self.reason.and_then(plain_wording) else {
            return self
                .text
                .clone()
                .unwrap_or_else(|| "OpenCode reported a failed execution".to_owned());
        };

        match provider.is_empty() {
            true => plain.to_owned(),
            false => format!("{plain} ({provider})"),
        }
    }
}

fn plain_wording(reason: EndReason) -> Option<&'static str> {
    let text = match reason {
        EndReason::RateLimit => "OpenCode's provider is rate limiting requests. Try again shortly.",
        EndReason::UsageLimit => {
            "Usage limit reached for OpenCode's provider. Try again after it resets."
        }
        EndReason::Overloaded => "OpenCode's provider is overloaded right now. Try again shortly.",
        EndReason::SignedOut => {
            "OpenCode's provider rejected its sign-in. Run `opencode auth login`, then retry."
        }
        EndReason::ContextFull => {
            "The chat no longer fits the model's context window. Compact it or start a new chat."
        }
        EndReason::Aborted => return None,
    };

    Some(text)
}

pub fn classify(error: &Value) -> Option<EndReason> {
    let field = |name: &str| error.get(name).and_then(Value::as_str).unwrap_or_default();
    let kind = [field("type"), field("name")].join(" ");
    let status = ["status", "statusCode"]
        .iter()
        .find_map(|name| error.get(*name).and_then(Value::as_u64));
    let message = error_text(error).unwrap_or_default().to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| message.contains(word));

    if kind.contains("MessageAbortedError") || kind.trim() == "aborted" {
        return Some(EndReason::Aborted);
    }

    if kind.contains("provider.auth") || kind.contains("ProviderAuthError") {
        return Some(EndReason::SignedOut);
    }

    /* an empty balance is quota too, but 402 */
    if kind.contains("provider.free-limit")
        || (kind.contains("provider.quota") && status != Some(402))
    {
        return Some(EndReason::UsageLimit);
    }

    if field("classification") == "context-overflow" || has(&CONTEXT_WORDS) {
        return Some(EndReason::ContextFull);
    }

    if kind.contains("provider.rate-limit") || status == Some(429) {
        return Some(EndReason::RateLimit);
    }

    if matches!(status, Some(503 | 529)) || has(&["overloaded"]) {
        return Some(EndReason::Overloaded);
    }

    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_402_quota_is_billing_not_a_usage_limit() {
        let broke =
            json!({"type": "provider.quota", "message": "Insufficient balance", "status": 402});

        assert_eq!(classify(&broke), None);
        assert_eq!(Failure::of(&broke).message(), "Insufficient balance");
    }

    #[test]
    fn a_bare_429_is_a_rate_limit() {
        let busy = json!({"type": "provider.error", "message": "slow down", "statusCode": 429});

        assert_eq!(classify(&busy), Some(EndReason::RateLimit));
    }
}

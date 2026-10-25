use serde_json::Value;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::run_end::{EndReason, RunNotice};

use super::Normalizer;
use crate::ending::TurnEnd;
use crate::wire::text_at;

/* a few reconnects are normal; say so once */
const RETRY_NOTICE_AT: u32 = 3;
const GENERIC_FAILURE: &str = "Codex could not finish this turn.";

/* codexErrorInfo: a code or {kind: {httpStatusCode}} */
pub fn classify(info: &Value) -> Option<EndReason> {
    if let Some(code) = info.as_str() {
        return match code {
            "usageLimitExceeded" => Some(EndReason::UsageLimit),
            "rateLimitExceeded" => Some(EndReason::RateLimit),
            "unauthorized" => Some(EndReason::SignedOut),
            "contextWindowExceeded" => Some(EndReason::ContextFull),
            "serverOverloaded" => Some(EndReason::Overloaded),
            _ => None,
        };
    }

    let status = info
        .as_object()?
        .values()
        .find_map(|detail| detail.get("httpStatusCode")?.as_u64())?;

    match status {
        401 => Some(EndReason::SignedOut),
        429 => Some(EndReason::RateLimit),
        503 | 529 => Some(EndReason::Overloaded),
        _ => None,
    }
}

impl Normalizer {
    /* willRetry is progress, never an outcome */
    pub(super) fn error_notice(&mut self, params: &Value) -> Vec<AdapterEvent> {
        let message = text_at(params, "/error/message");

        if params.get("willRetry").and_then(Value::as_bool) == Some(true) {
            self.retries += 1;

            if self.retries != RETRY_NOTICE_AT {
                return Vec::new();
            }

            let text = format!("Codex is retrying after an error: {message}");

            return vec![AdapterEvent::Notice(RunNotice::retrying(text))];
        }

        let reason = params.pointer("/error/codexErrorInfo").and_then(classify);

        self.failure = Some((reason, message.to_owned()));

        Vec::new()
    }

    /* a failed turn keeps its native class */
    pub(super) fn classified(&mut self, mut end: TurnEnd, params: &Value) -> TurnEnd {
        if end.status != TurnEndStatus::Failed {
            return end;
        }

        let (seen_reason, seen_message) = self.failure.take().unwrap_or_default();
        let reason = params
            .pointer("/turn/error/codexErrorInfo")
            .and_then(classify)
            .or(seen_reason);

        if end.error.as_deref() == Some(GENERIC_FAILURE) && !seen_message.is_empty() {
            end.error = Some(seen_message);
        }

        if let (Some(EndReason::UsageLimit), Some(at)) = (reason, self.full_window_reset()) {
            end.error = end
                .error
                .map(|error| format!("{error} The limit resets at {at}."));
        }

        end.reason = reason;

        end
    }

    fn full_window_reset(&self) -> Option<String> {
        self.limits
            .as_ref()?
            .windows
            .iter()
            .filter(|window| window.used_fraction.is_some_and(|used| used >= 1.0))
            .find_map(|window| window.resets_at.clone())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn codex_error_info_maps_to_end_reasons() {
        let cases = [
            (json!("usageLimitExceeded"), Some(EndReason::UsageLimit)),
            (json!("rateLimitExceeded"), Some(EndReason::RateLimit)),
            (json!("unauthorized"), Some(EndReason::SignedOut)),
            (json!("contextWindowExceeded"), Some(EndReason::ContextFull)),
            (json!("serverOverloaded"), Some(EndReason::Overloaded)),
            (json!("sandboxError"), None),
            (
                json!({ "responseTooManyFailedAttempts": { "httpStatusCode": 429 } }),
                Some(EndReason::RateLimit),
            ),
            (
                json!({ "httpConnectionFailed": { "httpStatusCode": 401 } }),
                Some(EndReason::SignedOut),
            ),
            (
                json!({ "responseStreamDisconnected": { "httpStatusCode": null } }),
                None,
            ),
        ];

        for (info, expected) in cases {
            assert_eq!(classify(&info), expected, "{info}");
        }
    }
}

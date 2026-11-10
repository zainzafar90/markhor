use serde_json::Value;

use crate::wire::ResultFrame;

const COMPACT_FAILED: &str = "Claude could not compact the conversation.";

pub fn assistant_error_text(code: &str) -> String {
    let text = match code {
        "authentication_failed" => "Authentication failed. Sign in to Claude again.",
        "oauth_org_not_allowed" => "This organization isn't allowed to use Claude here.",
        "billing_error" => "Billing error. Check your Claude plan or payment method.",
        "rate_limit" => "Claude usage limit reached. Try again after the limit resets.",
        "overloaded" => "Claude is overloaded right now. Try again shortly.",
        "invalid_request" => "The request was rejected as invalid.",
        "model_not_found" => "The selected model isn't available.",
        "server_error" => "Claude had a server error. Try again.",
        "max_output_tokens" => "The reply hit the maximum output length.",
        "unknown" => "Claude returned an unspecified error.",
        other => return format!("Claude error: {other}"),
    };

    text.to_owned()
}

fn subtype_text(subtype: &str) -> &'static str {
    match subtype {
        "error_max_turns" => "The run hit the maximum number of turns.",
        "error_max_budget_usd" => "The run hit its cost budget.",
        "error_max_structured_output_retries" => "The run exhausted its structured-output retries.",
        _ => "The run ended with an error.",
    }
}

fn is_internal_diagnostic(message: &str) -> bool {
    message.contains("[ede_diagnostic]")
}

pub fn compact_failed(result: &ResultFrame) -> bool {
    result.compact_result.as_deref() == Some("failed")
}

pub fn result_failed(result: &ResultFrame) -> bool {
    result.subtype != "success" || result.is_error || compact_failed(result)
}

pub fn result_error_text(result: &ResultFrame) -> String {
    let messages: Vec<String> = result
        .errors
        .iter()
        .map(|error| match error {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        })
        .filter(|message| {
            let diagnostic = is_internal_diagnostic(message);

            if diagnostic {
                tracing::debug!(bytes = message.len(), "claude diagnostic not surfaced");
            }

            !diagnostic
        })
        .collect();

    if !messages.is_empty() {
        return messages.join("; ");
    }

    let reported = result.result.as_deref().map(str::trim).unwrap_or("");

    if result.is_error && !reported.is_empty() {
        return reported.to_owned();
    }

    if compact_failed(result) {
        return COMPACT_FAILED.to_owned();
    }

    subtype_text(&result.subtype).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Frame, parse_frame};

    fn result(line: &str) -> ResultFrame {
        match parse_frame(line) {
            Ok(Frame::Result(frame)) => frame,
            other => panic!("not a result: {other:?}"),
        }
    }

    #[test]
    fn diagnostics_are_dropped_and_real_errors_kept() {
        let frame = result(
            r#"{"type":"result","subtype":"error_during_execution","errors":["[ede_diagnostic] x","Real failure"]}"#,
        );

        assert!(result_failed(&frame));
        assert_eq!(result_error_text(&frame), "Real failure");
    }

    #[test]
    fn a_dropped_diagnostic_is_never_logged() {
        let frame = result(
            r#"{"type":"result","subtype":"error_during_execution","errors":["[ede_diagnostic] ghp_fake0123456789"]}"#,
        );
        let logged = crate::log_capture::logged(|| {
            result_error_text(&frame);
        });

        assert!(!logged.contains("ghp_fake"), "{logged}");
    }

    #[test]
    fn empty_errors_fall_back_to_subtype_wording() {
        let frame = result(r#"{"type":"result","subtype":"error_max_turns","errors":[]}"#);

        assert_eq!(
            result_error_text(&frame),
            "The run hit the maximum number of turns."
        );
    }

    #[test]
    fn success_marked_is_error_uses_result_text() {
        let frame = result(
            r#"{"type":"result","subtype":"success","is_error":true,"result":"Invalid API key"}"#,
        );

        assert!(result_failed(&frame));
        assert_eq!(result_error_text(&frame), "Invalid API key");
    }

    #[test]
    fn unknown_codes_keep_the_raw_code() {
        assert_eq!(assistant_error_text("teapot"), "Claude error: teapot");
    }
}

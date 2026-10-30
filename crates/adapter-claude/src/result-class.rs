use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::run_end::EndReason;
use markhor_contract::usage_limits::rfc3339_from_unix;

use crate::ending::TurnEnd;
use crate::failure::{assistant_error_text, result_error_text, result_failed};
use crate::wire::ResultFrame;

const CONTEXT_FULL: &str = "Claude's context window is full. Run /compact or start a new chat.";
const OVERLOADED: &str = "Claude is overloaded right now. Try again shortly.";
const SIGNED_OUT: &str = "Authentication failed. Sign in to Claude again.";
const ABORTED: &str = "Claude stopped the turn early (aborted).";

/* terminal reasons that mean the turn failed */
const FAILED_TERMINALS: [&str; 11] = [
    "api_error",
    "malformed_tool_use_exhausted",
    "budget_exhausted",
    "structured_output_retry_exhausted",
    "tool_deferred_unavailable",
    "turn_setup_failed",
    "blocking_limit",
    "rapid_refill_breaker",
    "prompt_too_long",
    "model_error",
    "image_error",
];

/* what the turn's own signals say */
pub struct Signals<'a> {
    pub assistant_code: Option<&'a str>,
    /* reset of a window reported rejected */
    pub rejected_reset: Option<&'a str>,
}

/* the result's native signals, never Completed when failing */
pub fn result_end(result: &ResultFrame, signals: &Signals<'_>) -> TurnEnd {
    let terminal = result.terminal_reason.as_deref().unwrap_or("");
    let status = result.api_error_status;
    let code = signals.assistant_code;

    if matches!(terminal, "aborted_streaming" | "aborted_tools") {
        return TurnEnd::classified(
            TurnEndStatus::Interrupted,
            ABORTED.to_owned(),
            EndReason::Aborted,
        );
    }

    let failed = result_failed(result)
        || code.is_some()
        || FAILED_TERMINALS.contains(&terminal)
        || matches!(status, Some(429 | 529));

    if !failed {
        return TurnEnd::new(TurnEndStatus::Completed, None);
    }

    if terminal == "prompt_too_long" {
        return failed_as(CONTEXT_FULL.to_owned(), EndReason::ContextFull);
    }

    if status == Some(429) || code == Some("rate_limit") || signals.rejected_reset.is_some() {
        let reset = signals
            .rejected_reset
            .map(str::to_owned)
            .or_else(|| reset_in_text(result));

        return failed_as(usage_limit_text(reset.as_deref()), EndReason::UsageLimit);
    }

    if status == Some(529) || code == Some("overloaded") {
        return failed_as(OVERLOADED.to_owned(), EndReason::Overloaded);
    }

    if status == Some(401) || code == Some("authentication_failed") {
        return failed_as(SIGNED_OUT.to_owned(), EndReason::SignedOut);
    }

    /* blocking_limit without rate evidence: context */
    if terminal == "blocking_limit" {
        return failed_as(CONTEXT_FULL.to_owned(), EndReason::ContextFull);
    }

    let error = match code {
        Some(code) => assistant_error_text(code),
        None => result_error_text(result),
    };

    TurnEnd::new(TurnEndStatus::Failed, Some(error))
}

fn usage_limit_text(reset: Option<&str>) -> String {
    match reset {
        Some(reset) => format!("Claude usage limit reached. It resets at {reset}."),
        None => assistant_error_text("rate_limit"),
    }
}

/* older CLIs: "usage limit reached|<unix seconds>" */
fn reset_in_text(result: &ResultFrame) -> Option<String> {
    let (_, seconds) = result.result.as_deref()?.rsplit_once('|')?;

    rfc3339_from_unix(seconds.trim().parse().ok()?)
}

fn failed_as(error: String, reason: EndReason) -> TurnEnd {
    TurnEnd::classified(TurnEndStatus::Failed, error, reason)
}

#[cfg(test)]
#[path = "result-class-tests.rs"]
mod tests;
